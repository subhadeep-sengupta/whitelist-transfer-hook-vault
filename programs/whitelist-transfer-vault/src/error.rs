use anchor_lang::prelude::*;

#[error_code]
pub enum VaultError {
    #[msg("You are not authorized to perform this action")]
    Unauthorized,
    #[msg("Mint has not been initialized yet")]
    MintNotInitialized,
    #[msg("User is not whitelisted")]
    NotWhitelisted,
    #[msg("Transfer hook invoked outside a transferring context")]
    NotTransferring,
}
