use pinocchio::error::ProgramError;


#[repr(u32)]
pub enum VaultError {
    NotEnoughFunds     = 0,
    InvalidVaultPda    = 1,
    InvalidStatePda    = 2,
    InvalidOwner       = 3,
}


impl From<VaultError> for ProgramError {
    fn from(e: VaultError) -> Self {
        ProgramError::Custom(e as u32)
    }
}