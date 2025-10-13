import { Program } from "@coral-xyz/anchor";
import { PublicKey, TransactionInstruction } from "@solana/web3.js";
import {
  PROGRAM_ID,
  PREFIX_OPTION_SERIES,
  PREFIX_QUOTE_AUTHORITY,
  PREFIX_LIQUIDITY_PROVIDER,
  PREFIX_LP_TOKEN_MINT,
  PREFIX_OPTION_POSITION,
  PREFIX_POOL,
  PREFIX_POOL_VAULT,
} from "./constants";
import { OffchainQuote } from "./types";

export function findQuoteAuthorityPda(
  programId: PublicKey = PROGRAM_ID
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([PREFIX_QUOTE_AUTHORITY], programId);
}

function toU64Bytes(value: bigint | number): Buffer {
  const asBigInt = typeof value === "bigint" ? value : BigInt(value);
  const buf = Buffer.alloc(8);
  buf.writeBigUInt64LE(asBigInt);
  return buf;
}

function toI64Bytes(value: bigint | number): Buffer {
  const asBigInt = typeof value === "bigint" ? value : BigInt(value);
  const buf = Buffer.alloc(8);
  buf.writeBigInt64LE(asBigInt);
  return buf;
}

export function findOptionSeriesPda(
  pool: PublicKey,
  underlyingMint: PublicKey,
  strikePrice: bigint | number,
  expiryTimestamp: bigint | number,
  optionType: number,
  programId: PublicKey = PROGRAM_ID
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [
      PREFIX_OPTION_SERIES,
      pool.toBuffer(),
      underlyingMint.toBuffer(),
      toU64Bytes(strikePrice),
      toI64Bytes(expiryTimestamp),
      Buffer.from([optionType]),
    ],
    programId
  );
}

export function findPoolPda(
  admin: PublicKey,
  usdcMint: PublicKey,
  programId: PublicKey = PROGRAM_ID
) {
  return PublicKey.findProgramAddressSync(
    [PREFIX_POOL, admin.toBuffer(), usdcMint.toBuffer()],
    programId
  );
}

export function findLpMintPda(
  pool: PublicKey,
  programId: PublicKey = PROGRAM_ID
) {
  return PublicKey.findProgramAddressSync(
    [PREFIX_LP_TOKEN_MINT, pool.toBuffer()],
    programId
  );
}

export function findPoolVaultPda(
  pool: PublicKey,
  programId: PublicKey = PROGRAM_ID
) {
  return PublicKey.findProgramAddressSync(
    [PREFIX_POOL_VAULT, pool.toBuffer()],
    programId
  );
}

export function findOptionPositionPda(
  optionSeries: PublicKey,
  owner: PublicKey,
  programId: PublicKey = PROGRAM_ID
) {
  return PublicKey.findProgramAddressSync(
    [PREFIX_OPTION_POSITION, optionSeries.toBuffer(), owner.toBuffer()],
    programId
  );
}

export function findProviderCooldownPda(
  pool: PublicKey,
  provider: PublicKey,
  programId: PublicKey = PROGRAM_ID
) {
  return PublicKey.findProgramAddressSync(
    [PREFIX_LIQUIDITY_PROVIDER, pool.toBuffer(), provider.toBuffer()],
    programId
  );
}

export async function buildVerifyQuoteSignatureIx(
  program: Program,
  quote: OffchainQuote,
  opts?: {
    quoteAuthority?: PublicKey;
  }
): Promise<TransactionInstruction> {
  const [defaultQuoteAuthority] = findQuoteAuthorityPda(program.programId);
  const quoteAuthority = opts?.quoteAuthority ?? defaultQuoteAuthority;

  return program.methods
    .verifyQuoteSignature(quote)
    .accounts({ quoteAuthority })
    .instruction();
}
