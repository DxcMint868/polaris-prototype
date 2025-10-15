import { PublicKey } from "@solana/web3.js";

export const PROGRAM_ID = new PublicKey(
  "HdC6LZCzYPrvj2yT23VneD49jN1mMffKHPDoy4EyMMbs"
);
// Raw program id string exported for convenience
export const POLARIS_PROGRAM_ID = "HdC6LZCzYPrvj2yT23VneD49jN1mMffKHPDoy4EyMMbs";

export const PREFIX_POOL = Buffer.from("pool");
export const PREFIX_LP_TOKEN_MINT = Buffer.from("lp_token_mint");
export const PREFIX_QUOTE_AUTHORITY = Buffer.from("quote_authority");
export const PREFIX_OPTION_SERIES = Buffer.from("option_series");
export const PREFIX_OPTION_POSITION = Buffer.from("option_position");
export const PREFIX_POOL_VAULT = Buffer.from("pool_vault");
export const PREFIX_OPTION_TOKEN_MINT = Buffer.from("option_token_mint");
export const PREFIX_LIQUIDITY_PROVIDER = Buffer.from("provider_cooldown");

export const ORDER_SIZE_SCALE = 1_000_000n;
export const PREMIUM_PRICE_SCALE = 1_000_000_000n;
export const BPS_DENOMINATOR = 10_000n;

export const DEFAULT_QUOTE_VERSION = 1;
