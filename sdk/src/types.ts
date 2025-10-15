import { PublicKey } from "@solana/web3.js";
import { BN } from "@coral-xyz/anchor";

export interface OffchainQuote {
  version: number;
  buyer: PublicKey;
  underlyingAssetMint: PublicKey;
  strikePrice: BN;
  expiryTimestamp: BN;
  optionType: number;
  size: BN;
  premium: BN;
  maxPayout: BN;
  greeksDeltaBps: BN;
  timestamp: BN;
  nonce: BN;
  signature: Uint8Array | number[];
}

export type OffchainQuoteInput = Omit<OffchainQuote, "signature"> & {
  signature?: Uint8Array | number[];
};

export interface SignedQuotePayload {
  quote: OffchainQuote;
  signature: Uint8Array;
  digest: Uint8Array;
}
