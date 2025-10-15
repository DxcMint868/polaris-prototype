/// Custom error codes for PowerDEX options AMM
use anchor_lang::prelude::*;

// ==================== Quote & Authentication Errors ====================

#[error_code]
pub enum QuoteError {
    #[msg("Invalid quote signature")]
    InvalidSignature,

    #[msg("Quote has expired or timestamp is too old")]
    Expired,

    #[msg("Nonce has already been used (replay attack prevented)")]
    NonceAlreadyUsed,

    #[msg("Maximum payout must be greater than zero")]
    MaxPayoutTooLow,

    #[msg("Quote data is invalid or inconsistent")]
    InvalidQuoteData,

    // #[msg("Missing Ed25519 instruction for signature verification")]
    // MissingEd25519Instruction,
}

// ==================== Trading & Validation Errors ====================

#[error_code]
pub enum TradingError {
    #[msg("Trade size exceeds maximum allowed per transaction")]
    SizeTooLarge,

    #[msg("Premium is below minimum required")]
    PremiumTooLow,

    #[msg("Risk threshold exceeded: trade would expose pool to excessive risk")]
    RiskThresholdExceeded,

    #[msg("Strike price is invalid or out of bounds")]
    InvalidStrike,

    #[msg("Expiry timestamp is invalid or in the past")]
    InvalidExpiry,

    #[msg("Option type must be Call or Put")]
    InvalidOptionType,
}

// ==================== Option Lifecycle Errors ====================

#[error_code]
pub enum OptionError {
    #[msg("Option has not yet expired")]
    NotExpired,

    #[msg("Option has already expired and cannot be traded")]
    Expired,

    #[msg("Option series is not listed")]
    NotListed,

    #[msg("Option has already been exercised")]
    AlreadyExercised,

    #[msg("Position does not match the option series")]
    OptionSeriesMismatch,

    #[msg("Settlement price is stale or unavailable")]
    StaleSettlementPrice,

    #[msg("Cannot settle option that is not in the money")]
    OptionNotInTheMoney,
}

// ==================== Liquidity & Pool Errors ====================

#[error_code]
pub enum LiquidityError {
    #[msg("Insufficient pool liquidity to cover payout")]
    InsufficientPoolLiquidity,

    #[msg("Withdrawal cooldown period has not elapsed")]
    CooldownNotElapsed,

    #[msg("Insufficient LP shares to withdraw requested amount")]
    InsufficientLPShares,

    #[msg("Pool is paused, operations are not allowed")]
    PoolPaused,

    #[msg("Amount must be greater than zero")]
    AmountTooSmall,
}

// ==================== Math & Computation Errors ====================

#[error_code]
pub enum MathError {
    #[msg("Arithmetic overflow occurred")]
    Overflow,

    #[msg("Arithmetic underflow occurred")]
    Underflow,

    #[msg("Division by zero attempted")]
    DivisionByZero,
}

// ==================== Token & Account Errors ====================

#[error_code]
pub enum TokenError {
    #[msg("Invalid token mint provided")]
    InvalidMint,

    #[msg("Invalid decimals for token")]
    InvalidDecimals,
}

// ==================== Access Control Errors ====================

#[error_code]
pub enum AccessError {
    #[msg("Unauthorized: caller does not have required permissions")]
    Unauthorized,
}
