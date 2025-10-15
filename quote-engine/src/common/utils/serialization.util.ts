import { OffchainQuote } from "polaris-sdk";
import { BorshCoder } from "@coral-xyz/anchor";
import { PublicKey } from "@solana/web3.js";
import { POLARIS_IDL } from "polaris-sdk";

// /**
//  * Manually serialize OffchainQuote to bytes matching Anchor's AnchorSerialize layout.
//  * This ensures exact byte-for-byte compatibility with the Rust struct.
//  *
//  * Field order and sizes MUST match programs/polaris-prototype/src/types/offchain_quote.rs
//  */
// export function serializeOffchainQuote(quote: OffchainQuote): Uint8Array {
//   // Calculate total size:
//   // u8 (1) + Pubkey (32) + Pubkey (32) + u64 (8) + i64 (8) + u8 (1)
//   // + u64 (8) + u64 (8) + u64 (8) + i64 (8) + i64 (8) + u64 (8) + [u8;64] (64)
//   // Total: 202 bytes
//   const buffer = Buffer.alloc(202);
//   let offset = 0;

//   // version: u8
//   buffer.writeUInt8(quote.version, offset);
//   offset += 1;

//   // buyer: Pubkey ([u8; 32])
//   buffer.set(quote.buyer, offset);
//   offset += 32;

//   // underlyingMint: Pubkey ([u8; 32])
//   buffer.set(quote.underlyingMint, offset);
//   offset += 32;

//   // strikePrice: u64 (little-endian)
//   buffer.writeBigUInt64LE(BigInt(quote.strikePrice.toString()), offset);
//   offset += 8;

//   // expiryTimestamp: i64 (little-endian, signed)
//   buffer.writeBigInt64LE(BigInt(quote.expiryTimestamp.toString()), offset);
//   offset += 8;

//   // optionType: u8
//   buffer.writeUInt8(quote.optionType, offset);
//   offset += 1;

//   // size: u64 (little-endian)
//   buffer.writeBigUInt64LE(BigInt(quote.size.toString()), offset);
//   offset += 8;

//   // premium: u64 (little-endian)
//   buffer.writeBigUInt64LE(BigInt(quote.premium.toString()), offset);
//   offset += 8;

//   // maxPayout: u64 (little-endian)
//   buffer.writeBigUInt64LE(BigInt(quote.maxPayout.toString()), offset);
//   offset += 8;

//   // greeksDeltaBps: i64 (little-endian, signed)
//   buffer.writeBigInt64LE(BigInt(quote.greeksDeltaBps.toString()), offset);
//   offset += 8;

//   // timestamp: i64 (little-endian, signed)
//   buffer.writeBigInt64LE(BigInt(quote.timestamp.toString()), offset);
//   offset += 8;

//   // nonce: u64 (little-endian)
//   buffer.writeBigUInt64LE(BigInt(quote.nonce.toString()), offset);
//   offset += 8;

//   // signature: [u8; 64]
//   buffer.set(quote.signature, offset);
//   offset += 64;

//   return buffer;
// }

// TODO: fix this
const borshCoder = new BorshCoder(POLARIS_IDL as any);

/**
 * Compute the message digest (Keccak-256 hash) for signature verification.
 * MUST match the on-chain message_digest() implementation in Polaris Solana program.
 */
export function computeMessageDigest(quote: OffchainQuote): Uint8Array {
  const { keccak256 } = require("js-sha3");

  // Clone and zero out signature before hashing (matching Rust implementation)
  // Ensure signature is zeroed for hashing
  const quoteWithSignature = {
    ...quote,
    signature: new Uint8Array(64),
  } as OffchainQuote;

  // Prepare an object matching the IDL's expectations:
  // - pubkey fields are encoded as PublicKey instances (BorshCoder calls .toBuffer on them)
  // - signature (fixed-size byte array) is provided as a Buffer
  const toEncode = {
    ...quoteWithSignature,
    buyer: new PublicKey((quoteWithSignature as any).buyer),
    underlyingMint: new PublicKey((quoteWithSignature as any).underlyingAssetMint),
    signature: Buffer.from(quoteWithSignature.signature as any),
  };

  // Use the schema as the first argument to serialize
  const serialized = borshCoder.types.encode("OffchainQuote", toEncode);
  const hash = keccak256.array(serialized); // returns number[]

  return Uint8Array.from(hash);
}
