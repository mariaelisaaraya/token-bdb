use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum TokenError {
    AlreadyInitialized = 1,
    InvalidAmount = 2,
    InsufficientBalance = 3,
    InsufficientAllowance = 4,
    NotInitialized = 5,
    InvalidDecimals = 6,
    OverflowError = 7,
    InvalidRecipient = 8,
    InvalidMetadata = 9,
}
