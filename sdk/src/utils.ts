import { Program, BN } from "@coral-xyz/anchor";
import { Keypair, PublicKey } from "@solana/web3.js";
import { keccak_256 } from "@noble/hashes/sha3";
import nacl from "tweetnacl";
import { OffchainQuote, OffchainQuoteInput, SignedQuotePayload } from "./types";

const ZERO_SIGNATURE: number[] = new Array(64).fill(0);

function toNumberArray(signature: Uint8Array | number[] | undefined): number[] {
  if (!signature) {
    return [...ZERO_SIGNATURE];
  }
  return Array.from(signature);
}

function normalizeField(value: BN | number | bigint): BN {
  if (BN.isBN(value)) {
    return value as BN;
  }
  if (typeof value === "bigint") {
    return new BN(value.toString());
  }
  return new BN(value);
}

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

function encodeQuote(program: Program, quote: OffchainQuote): Buffer {
  // The IDL/type name casing can differ depending on how the IDL was loaded.
  // Find the actual type name registered in the program IDL (case-insensitive)
  try {
    // @ts-ignore
    const idlTypes: Array<any> =
      (program.idl && (program.idl as any).types) || [];
    const desired = idlTypes.find(
      (t: any) => t && t.name && t.name.toLowerCase() === "offchainquote"
    );
    const typeName = desired ? desired.name : "OffchainQuote";
    return program.coder.types.encode(typeName, quote);
  } catch (e) {
    // Fallback to the original literal; let the encoder throw the original error if it still fails
    return program.coder.types.encode("OffchainQuote", quote);
  }
}

export function hashQuote(
  program: Program,
  quoteInput: OffchainQuoteInput
): Uint8Array {
  const quote = normalizeQuote({ ...quoteInput, signature: ZERO_SIGNATURE });
  const encoded = encodeQuote(program, quote);
  return keccak_256(encoded);
}

export function signQuote(
  program: Program,
  quoteInput: OffchainQuoteInput,
  signer: Keypair
): SignedQuotePayload {
  const digest = hashQuote(program, quoteInput);
  const signature = nacl.sign.detached(digest, signer.secretKey);
  const signedQuote = normalizeQuote({ ...quoteInput, signature });

  return {
    quote: signedQuote,
    signature,
    digest,
  };
}

export function verifyQuoteSignatureLocal(
  program: Program,
  quote: OffchainQuote,
  signer: PublicKey
): boolean {
  const digest = hashQuote(program, quote);
  return nacl.sign.detached.verify(
    digest,
    Uint8Array.from(quote.signature),
    signer.toBytes()
  );
}
