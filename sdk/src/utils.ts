import { BN } from "@coral-xyz/anchor";
import { OffchainQuote, OffchainQuoteInput } from "./types";

export const ZERO_SIGNATURE: number[] = new Array(64).fill(0);

export function toU64Bytes(value: bigint | number): Buffer {
  const asBigInt = typeof value === "bigint" ? value : BigInt(value);
  const buf = Buffer.alloc(8);
  buf.writeBigUInt64LE(asBigInt);
  return buf;
}

export function toI64Bytes(value: bigint | number): Buffer {
  const asBigInt = typeof value === "bigint" ? value : BigInt(value);
  const buf = Buffer.alloc(8);
  buf.writeBigInt64LE(asBigInt);
  return buf;
}

export function normalizeField(value: BN | number | bigint): BN {
  if (BN.isBN(value)) {
    return value as BN;
  }
  if (typeof value === "bigint") {
    return new BN(value.toString());
  }
  return new BN(value);
}

function toNumberArray(signature: Uint8Array | number[] | undefined): number[] {
  if (!signature) {
    return [...ZERO_SIGNATURE];
  }
  return Array.from(signature);
}

/**
 * Normalize a quote input to ensure all fields use correct types (PublicKey, BN)
 */
export function normalizeQuote(input: OffchainQuoteInput): OffchainQuote {
  return {
    version: input.version,
    buyer: input.buyer,
    underlyingAssetMint: input.underlyingAssetMint,
    strikePrice: normalizeField(input.strikePrice),
    expiryTimestamp: normalizeField(input.expiryTimestamp),
    optionType: input.optionType,
    size: normalizeField(input.size),
    premium: normalizeField(input.premium),
    maxPayout: normalizeField(input.maxPayout),
    greeksDeltaBps: normalizeField(input.greeksDeltaBps),
    timestamp: normalizeField(input.timestamp),
    nonce: normalizeField(input.nonce),
    signature: toNumberArray(input.signature),
  };
}
