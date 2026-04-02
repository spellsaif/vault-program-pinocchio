use pinocchio::{AccountView, ProgramResult, cpi::{Signer, invoke_signed}, error::ProgramError, instruction::{InstructionAccount, InstructionView}};
use pinocchio::{cpi::Seed};
use crate::{error::VaultError, state::VaultState};
use pinocchio_system::ID;



pub fn process_close(accounts: &[AccountView], _data: &[u8]) -> ProgramResult {
    let [owner, state_pda, vault_pda, _system_program, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    if !owner.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }

    let (state_bump, vault_bump, stored_owner) = {
        let borrowed = state_pda.try_borrow()?;
        let state = unsafe {
            VaultState::from_bytes(&borrowed)
        };

        (state.state_bump, state.vault_bump, state.owner.clone())

    };


    if &stored_owner != owner.address() {
        return Err(VaultError::InvalidOwner.into());
    }

    // Drain Vault -> Owner
    let vault_lamports = vault_pda.lamports();

    if vault_lamports > 0 {
        let instruction_accounts = [
            InstructionAccount::writable_signer(vault_pda.address()),
            InstructionAccount::writable(owner.address())
        ];

        let mut ix_data = [0u8; 12];
        ix_data[0] = 2;
        ix_data[4..12].copy_from_slice(&vault_lamports.to_le_bytes());

        let instruction = InstructionView{
            program_id: &ID,
            accounts: &instruction_accounts,
            data: &ix_data
        };

        let vault_bump_ref = [vault_bump];

        let vault_seeds = &[
            Seed::from(b"vault".as_slice()),
            Seed::from(owner.address().as_ref()),
            Seed::from(vault_bump_ref.as_slice())
        ];

        invoke_signed(&instruction, &[vault_pda, owner], &[Signer::from(vault_seeds)])?;


    }

    // Drain state rent -> owner by direct lamport manipulation 
    // This is the standard close pattern in pinocchio — the runtime
    // garbage collects zero-lamport accounts at end of transaction

    let state_lamports = state_pda.lamports();

    let instruction_accounts = [
        InstructionAccount::writable_signer(state_pda.address()),
        InstructionAccount::writable(owner.address())
    ];

    let mut ix_data = [0u8; 12];
    ix_data[0] = 2;
    ix_data[4..12].copy_from_slice(&state_lamports.to_le_bytes());

    let instruction = InstructionView{
        program_id: &ID,
        data: &ix_data,
        accounts: &instruction_accounts
    };

    let state_bump_ref = [state_bump];

    let state_seeds = &[
        Seed::from(b"state".as_slice()),
        Seed::from(owner.address().as_ref()),
        Seed::from(state_bump_ref.as_slice())
    ];

    invoke_signed(&instruction, &[state_pda, owner], &[Signer::from(state_seeds)])?;

    Ok(())
}