

use pinocchio::{AccountView, Address, ProgramResult, cpi::{Signer, invoke_signed}, error::ProgramError, instruction::{InstructionAccount, InstructionView}};
use pinocchio_system::ID;

use crate::{error::VaultError, state::VaultState};

use pinocchio::{cpi::Seed};


pub fn process_withdraw(accounts: &[AccountView], data: &[u8]) -> ProgramResult {

    let [owner, state_pda, vault_pda, _system_program, ..] = accounts else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    if data.len() < 8 {
        return Err(ProgramError::InvalidInstructionData);
    }

    let amount = u64::from_le_bytes(data[..8].try_into().unwrap());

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

    let expected_state = Address::create_program_address(
        &[
            b"state".as_slice(),
            owner.address().as_ref(),
            &[state_bump]
        ],
        &ID
    )?;

    if &expected_state != state_pda.address() {
        return Err(VaultError::InvalidStatePda.into());
    }

    let expected_vault = Address::create_program_address(
        &[
            b"vault".as_slice(),
            owner.address().as_ref(),
            &[vault_bump]
        ],
        &ID
    )?;

    if &expected_vault != vault_pda.address() {
        return Err(VaultError::InvalidVaultPda.into());
    }

    if vault_pda.lamports() < amount {
        return Err(VaultError::NotEnoughFunds.into());

    }

    let instruction_accounts = [
        InstructionAccount::writable_signer(vault_pda.address()),
        InstructionAccount::writable(owner.address() )
    ];

    let mut ix_data = [0u8; 12];

    ix_data[0] = 2;
    ix_data[4..12].copy_from_slice(&amount.to_le_bytes());

    let instruction = InstructionView{
        program_id: &ID,
        accounts: &instruction_accounts,
        data: &ix_data
    };

    let vault_bump_ref = [vault_bump];

    let vauld_seeds = &[
        Seed::from(b"vault".as_slice()),
        Seed::from(owner.address().as_ref()),
        Seed::from(vault_bump_ref.as_slice()),
    ];

    invoke_signed(&instruction, &[vault_pda, owner], &[Signer::from(vauld_seeds)])?;

    Ok(())
}