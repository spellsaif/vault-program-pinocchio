
use pinocchio::{AccountView, Address, ProgramResult, cpi::{Seed, Signer}, error:: ProgramError};
use pinocchio_system::{ID, instructions::CreateAccount};

use crate::{error::VaultError, state::VaultState};




pub fn process_initialize(accounts: &[AccountView], data: &[u8]) -> ProgramResult {
    let [owner, state_pda, vault_pda, _system_program, ..] = accounts else {
        return Err(ProgramError::InvalidAccountData);
    };

    if data.len() < 2 {
        return Err(ProgramError::InvalidInstructionData);
    }

    let state_bump = data[0];
    let vault_bump = data[1];

    if !owner.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }

    let expected_state = Address::create_program_address(
        &[b"state".as_slice(), owner.address().as_ref(), &[state_bump]],
        &ID
    )?;

    if state_pda.address() != &expected_state {
        return Err(VaultError::InvalidStatePda.into());
    }

    let expected_vault = Address::create_program_address(
        &[b"vault".as_slice(), owner.address().as_ref(), &[vault_bump]],
        &ID
    )?;

    if vault_pda.address() != &expected_vault {
        return Err(VaultError::InvalidVaultPda.into());
    }

    // Create state pda account via CPI
    let state_bump_ref = [state_bump];

    let state_seeds = &[
        Seed::from(b"state".as_slice()),
        Seed::from(owner.address().as_ref()),
        Seed::from(state_bump_ref.as_slice())
    ];

    CreateAccount{
        from: owner,
        to: state_pda,
        lamports: 890880,
        space: VaultState::LEN as u64,
        owner: &ID
    }
    .invoke_signed(&[Signer::from(state_seeds)])?;

    let mut data = state_pda.try_borrow_mut()?;

    let state = unsafe {
        VaultState::from_bytes_mut(&mut *data)
    };

    state.owner = owner.address().clone();
    state.state_bump = state_bump;
    state.vault_bump = vault_bump;
    state.total_deposited = 0;

    Ok(())

}