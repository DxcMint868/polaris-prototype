use anchor_lang::prelude::*;

/// Option type: Call or Put
#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum OptionType {
    Call,
    Put,
}

impl OptionType {
    pub fn as_u8(&self) -> u8 {
        match self {
            OptionType::Call => 0,
            OptionType::Put => 1,
        }
    }
}

/// OptionSeries: defines a unique option contract by the following quartet: (underlying, strike, expiry, type).
/// Each series has its own POT (PowerOption Token) SPL mint.
/// PDA seeds: [PREFIX_OPTION_SERIES, pool.key(), underlying_asset_mint, strike_bytes, expiry_bytes, type_byte]
#[account]
#[derive(Debug)]
pub struct OptionSeries {
    /// Pool that underwrites this option series
    pub pool: Pubkey,

    /// Underlying asset (base) mint (e.g., ETH, BTC, TRUMP)
    pub underlying_asset_mint: Pubkey,

    /// Quote asset mint (USDC) - inherited from pool but stored for validation
    pub quote_asset_mint: Pubkey,

    /// Spot price of the underlying asset at expiry
    pub spot_price_at_expiry: Option<u64>,

    /// Strike price denominated in micro-USDC per underlying unit (1 USDC = 1_000_000)
    pub strike_price: u64,

    /// Expiry timestamp (Unix seconds)
    pub expiry_timestamp: i64,

    /// Option type (Call or Put)
    pub option_type: OptionType,

    /// SPL mint for PowerOption Token (POT) representing long positions
    pub option_token_mint: Pubkey,

    /// Total PowerOption Token (POT) supply minted (each POT = 1 unit of the option, scaled by ORDER_SIZE_SCALE)
    pub option_token_supply: u64,

    /// Whether this series is still listed for trading
    pub is_listed: bool,

    /// PDA bump
    pub bump: u8,

    /// Reserved space for future potential update
    pub reserved: [u8; 64],
}

impl Space for OptionSeries {
    const INIT_SPACE: usize = (
        8   // anchor discriminator
        + 32 // pool (Pubkey)
        + 32 // underlying_asset_mint (Pubkey)
        + 32 // quote_asset_mint (Pubkey)
        + 9  // spot_price_at_expiry: Option<u64> (1 + 8)
        + 8  // strike_price (u64)
        + 8  // expiry_timestamp (i64)
        + 1  // option_type (u8)
        + 32 // option_token_mint (Pubkey)
        + 8  // option_token_supply (u64)
        + 16 // reserved_collateral (u128)
        + 1  // is_listed (bool)
        + 1  // bump (u8)
        + 64
        // reserved ([u8;64])
    );
}
