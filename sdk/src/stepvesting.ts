import { PublicKey } from "@solana/web3.js";
import {
  PREFIX_LIQUIDITY_PROVIDER,
  PREFIX_LP_TOKEN_MINT,
  PREFIX_OPTION_POSITION,
  PREFIX_POOL,
  PREFIX_POOL_VAULT,
  PROGRAM_ID,
} from "./constant";

export function findPoolPda(admin: PublicKey, usdcMint: PublicKey, programId: PublicKey = PROGRAM_ID) {
  return PublicKey.findProgramAddressSync([
    PREFIX_POOL,
    admin.toBuffer(),
    usdcMint.toBuffer(),
  ], programId);
}

export function findLpMintPda(pool: PublicKey, programId: PublicKey = PROGRAM_ID) {
  return PublicKey.findProgramAddressSync([
    PREFIX_LP_TOKEN_MINT,
    pool.toBuffer(),
  ], programId);
}

export function findPoolVaultPda(pool: PublicKey, programId: PublicKey = PROGRAM_ID) {
  return PublicKey.findProgramAddressSync([
    PREFIX_POOL_VAULT,
    pool.toBuffer(),
  ], programId);
}

export function findOptionPositionPda(
  optionSeries: PublicKey,
  owner: PublicKey,
  programId: PublicKey = PROGRAM_ID,
) {
  return PublicKey.findProgramAddressSync([
    PREFIX_OPTION_POSITION,
    optionSeries.toBuffer(),
    owner.toBuffer(),
  ], programId);
}

export function findProviderCooldownPda(
  pool: PublicKey,
  provider: PublicKey,
  programId: PublicKey = PROGRAM_ID,
) {
  return PublicKey.findProgramAddressSync([
    PREFIX_LIQUIDITY_PROVIDER,
    pool.toBuffer(),
    provider.toBuffer(),
  ], programId);
}
