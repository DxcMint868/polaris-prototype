/**
 * Type of option: Call or Put
 */
export enum OptionType {
  Call,
  Put,
}

export class CreateQuoteRequestDTO {
  /** Buyer's Solana public key (base58 string) */
  buyer!: string;

  /** Underlying asset mint address (e.g., ETH mint) */
  underlyingMint!: string;

  /** Strike price in micro-USDC per underlying unit (1 USDC = 1_000_000) */
  strikePrice!: string; // u64 as string to avoid precision loss

  /** Expiry timestamp as Unix seconds */
  expiryTimestamp!: number; // i64

  /** Option type: OptionType.Call or OptionType.Put */
  optionType!: OptionType;

  /** Size (number of contracts bought, scaled by ORDER_SIZE_SCALE = 1_000_000) */
  orderSize!: string;
}
