use pinocchio::{Address};

#[repr(C)]
pub struct VaultState {
    pub owner: Address,
    pub vault_bump: u8,
    pub state_bump: u8,
    pub total_deposited: u64,
}

impl VaultState {
    pub const LEN: usize = core::mem::size_of::<VaultState>();

    pub unsafe fn from_bytes(bytes: &[u8]) -> &Self {
        unsafe {&*(bytes.as_ptr() as *const Self)}
    }

    pub unsafe fn from_bytes_mut(bytes: &mut [u8]) -> &mut Self {
        unsafe {&mut*(bytes.as_mut_ptr() as *mut Self)}
    }
}

