use pinocchio::{AccountView, Address, ProgramResult, error:: ProgramError};
use pinocchio_system::{ID, instructions::Transfer};

use crate::{error::VaultError, state::VaultState};




pub fn process_deposit(accounts: &[AccountView], data: &[u8]) -> ProgramResult {

    let [owner, state_pda, vault_pda, _system_program, ..] = accounts else {
        return Err(ProgramError::InvalidAccountData);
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

    if state_pda.address() != &expected_state {
        return Err(VaultError::InvalidStatePda.into());
    }

    let expected_vault = Address::create_program_address(&[
            b"vault".as_slice(),
            owner.address().as_ref(),
            &[vault_bump]
        ],

        &ID
    )?;

    if vault_pda.address() != &expected_vault {
       return Err(VaultError::InvalidVaultPda)?; 
    }

    Transfer {
        from: owner,
        to: vault_pda,
        lamports: amount
    }
    .invoke()?;

    let mut borrowed = state_pda.try_borrow_mut()?;
    let state = unsafe {
        VaultState::from_bytes_mut(&mut *borrowed)
    };

    state.total_deposited = state.total_deposited.saturating_add(amount);

    Ok(())
}