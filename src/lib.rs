#![no_std]
use pinocchio::address::declare_id;
use pinocchio::nostd_panic_handler;
use pinocchio:: {AccountView, Address, ProgramResult, entrypoint, error::ProgramError};
pub mod instructions;
pub mod error;
pub mod state;
use instructions::deposit::process_deposit;
use instructions::initiaize::process_initialize;
use instructions::withdraw::process_withdraw;
use instructions::close::process_close;

declare_id!("46ei4rJa9gq1m11AkRR8vP3s2XLiarVM8q9ZU8uCsGpr");

nostd_panic_handler!();
#[cfg(feature="bpf-entrypoint")]
entrypoint!(process_instruction);


fn process_instruction(
    _program_id: &Address,
    accounts: &[AccountView],
    instruction_data: &[u8]
) -> ProgramResult {
    let (discriminator, data) = instruction_data.split_first().ok_or(ProgramError::InvalidInstructionData)?;

    match discriminator {
        0 => process_initialize(accounts, data),
        1 => process_deposit(accounts, data),
        2 => process_withdraw(accounts, data),
        3 => process_close(accounts, data),
        _ => Err(ProgramError::InvalidInstructionData),
    }


}


