/// Pool PDA seed prefix
pub const PREFIX_POOL: &[u8] = b"pool";

/// LP token mint PDA seed prefix
pub const PREFIX_LP_TOKEN_MINT: &[u8] = b"lp_token_mint";

/// Quote authority PDA seed prefix (off-chain pricing signer)
pub const PREFIX_QUOTE_AUTHORITY: &[u8] = b"quote_authority";

/// Option series PDA seed prefix
pub const PREFIX_OPTION_SERIES: &[u8] = b"option_series";

/// Option Position PDA seed prefix
pub const PREFIX_OPTION_POSITION: &[u8] = b"option_position";

/// Underlying asset config PDA seed prefix
pub const PREFIX_UNDERLYING_CONFIG: &[u8] = b"underlying_config";

/// Pool vault PDA seed prefix (holds LP collateral - stablecoins, other coins)
pub const PREFIX_POOL_VAULT: &[u8] = b"pool_vault";

/// Provider cooldown PDA seed prefix
pub const PREFIX_LIQUIDITY_PROVIDER: &[u8] = b"provider_cooldown";

/// Power Options Token (POT) mint PDA seed prefix - represent user's option position
pub const PREFIX_OPTION_TOKEN_MINT: &[u8] = b"option_token_mint";

// --- Time constants ---

/// Cooldown period for LP withdrawals (7 days in seconds)
pub const WITHDRAWAL_COOLDOWN_SECONDS: i64 = 7 * 24 * 60 * 60;

/// Maximum age for off-chain quotes (5 minutes in seconds)
pub const MAX_QUOTE_AGE_SECONDS: i64 = 5 * 60;

// --- Risk parameters ---

/// Max allowed exposure of pool TVL (70%)
pub const MAX_POOL_EXPOSURE_BPS: u16 = 7000; // 70 % in basis points

/// Basis points denominator (100% = 10,000 bps)
pub const BPS_DENOMINATOR: u64 = 10_000;

/// Safety factor for max notional calculation (1.2x scaled by 100)
pub const SAFETY_FACTOR: u64 = 120;

/// Minimum delta for risk calculation (0.5 scaled by 100)
pub const MIN_ABSOLUTE_DELTA_RISK: u64 = 50;

// Maximum delta for risk calculation (1.0 scaled by 100)
pub const MAX_ABSOLUTE_DELTA_RISK: u64 = 10000;

// --- Fee allocation (basis points) ---

/// Percentage of fee to go to LP pool (80%)
pub const FEE_TO_POOL_BPS: u16 = 8000;

/// Percentage of fee to go to treasury (10%)
pub const FEE_TO_TREASURY_BPS: u16 = 1000;

/// Percentage of fee to go to operations (10%)
pub const FEE_TO_OPERATIONS_BPS: u16 = 1000;

// --- Precision constants ---

/// Scaling factor for order size
pub const ORDER_SIZE_SCALE: u64 = 1_000_000;

/// Scaling factor for prices/premiums (1 USDC = 1.0 scaled by 1e9)
pub const PREMIUM_PRICE_SCALE: u128 = 1_000_000_000;

// --- Limits ---

/// Minimum premium in USDC (0.01 USDC in 6 decimals)
pub const MIN_PREMIUM_USDC_AMOUNT: u64 = 10_000;

/// Maximum option contracts per trade
pub const MAX_CONTRACTS_PER_TRADE: u64 = 1000;

/// Maximum strikes stored per options series (for future multi-strike support)
pub const MAX_STRIKES_PER_SERIES: usize = 50;

/// Reserved space for future fields in accounts
pub const RESERVED_BYTES: usize = 64;
