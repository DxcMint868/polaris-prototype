import { Program, AnchorProvider, Idl } from "@coral-xyz/anchor";
import {
  Connection,
  Keypair,
  PublicKey,
  TransactionInstruction,
} from "@solana/web3.js";
import { keccak_256 } from "@noble/hashes/sha3";
import nacl from "tweetnacl";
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
import { OffchainQuote, OffchainQuoteInput, SignedQuotePayload } from "./types";
import {
  toU64Bytes,
  toI64Bytes,
  normalizeQuote,
  ZERO_SIGNATURE,
} from "./utils";

// ============================================================================
// Main Polaris SDK Class
// ============================================================================

/**
 * Polaris SDK - A comprehensive client for interacting with the Polaris AMM protocol.
 *
 * This class provides:
 * - Quote signing and verification
 * - PDA (Program Derived Address) lookups
 * - Transaction instruction builders
 *
 * @example
 * ```typescript
 * const polaris = new Polaris(connection, idl);
 *
 * // Sign a quote
 * const { quote, signature } = polaris.signQuote(quoteInput, signer);
 *
 * // Find PDAs
 * const [quoteAuthority] = polaris.findQuoteAuthorityPda();
 * const [pool] = polaris.findPoolPda(admin, usdcMint);
 *
 * // Build instructions
 * const ix = await polaris.buildVerifyQuoteSignatureIx(quote);
 * ```
 */
export class Polaris {
  private program: Program;
  public readonly programId: PublicKey;

  constructor(
    connection: Connection,
    idl: Idl,
    programId: PublicKey = PROGRAM_ID
  ) {
    this.programId = programId;
    const provider = new AnchorProvider(
      connection,
      {} as any, // No wallet needed for read operations
      { commitment: "confirmed" }
    );
    this.program = new Program(idl, provider);
  }

  // ============================================================================
  // Quote Operations
  // ============================================================================

  /**
   * Hash a quote for signing using Keccak256
   */
  hashQuote(quoteInput: OffchainQuoteInput): Uint8Array {
    const quote = normalizeQuote({ ...quoteInput, signature: ZERO_SIGNATURE });
    const encoded = this.encodeQuote(quote);
    return keccak_256(encoded);
  }

  /**
   * Sign a quote with a keypair
   */
  signQuote(
    quoteInput: OffchainQuoteInput,
    signer: Keypair
  ): SignedQuotePayload {
    const digest = this.hashQuote(quoteInput);
    const signature = nacl.sign.detached(digest, signer.secretKey);
    const signedQuote = normalizeQuote({ ...quoteInput, signature });

    return {
      quote: signedQuote,
      signature,
      digest,
    };
  }

  /**
   * Verify a quote signature locally (off-chain) using Ed25519
   */
  verifyQuoteSignatureLocal(quote: OffchainQuote, signer: PublicKey): boolean {
    const digest = this.hashQuote(quote);
    return nacl.sign.detached.verify(
      digest,
      Uint8Array.from(quote.signature),
      signer.toBytes()
    );
  }

  // ============================================================================
  // PDA Finders
  // ============================================================================

  /**
   * Find the Quote Authority PDA
   */
  findQuoteAuthorityPda(): [PublicKey, number] {
    return PublicKey.findProgramAddressSync(
      [PREFIX_QUOTE_AUTHORITY],
      this.programId
    );
  }

  /**
   * Find the Option Series PDA for a given pool, underlying asset, strike, expiry, and option type
   */
  findOptionSeriesPda(
    pool: PublicKey,
    underlyingMint: PublicKey,
    strikePrice: bigint | number,
    expiryTimestamp: bigint | number,
    optionType: number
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
      this.programId
    );
  }

  /**
   * Find the Pool PDA for a given admin and USDC mint
   */
  findPoolPda(admin: PublicKey, usdcMint: PublicKey): [PublicKey, number] {
    return PublicKey.findProgramAddressSync(
      [PREFIX_POOL, admin.toBuffer(), usdcMint.toBuffer()],
      this.programId
    );
  }

  /**
   * Find the LP Token Mint PDA for a given pool
   */
  findLpMintPda(pool: PublicKey): [PublicKey, number] {
    return PublicKey.findProgramAddressSync(
      [PREFIX_LP_TOKEN_MINT, pool.toBuffer()],
      this.programId
    );
  }

  /**
   * Find the Pool Vault PDA for a given pool
   */
  findPoolVaultPda(pool: PublicKey): [PublicKey, number] {
    return PublicKey.findProgramAddressSync(
      [PREFIX_POOL_VAULT, pool.toBuffer()],
      this.programId
    );
  }

  /**
   * Find the Option Position PDA for a given option series and owner
   */
  findOptionPositionPda(
    optionSeries: PublicKey,
    owner: PublicKey
  ): [PublicKey, number] {
    return PublicKey.findProgramAddressSync(
      [PREFIX_OPTION_POSITION, optionSeries.toBuffer(), owner.toBuffer()],
      this.programId
    );
  }

  /**
   * Find the Provider Cooldown PDA for a given pool and provider
   */
  findProviderCooldownPda(
    pool: PublicKey,
    provider: PublicKey
  ): [PublicKey, number] {
    return PublicKey.findProgramAddressSync(
      [PREFIX_LIQUIDITY_PROVIDER, pool.toBuffer(), provider.toBuffer()],
      this.programId
    );
  }

  // ============================================================================
  // Instruction Builders
  // ============================================================================

  /**
   * Build a verify_quote_signature instruction
   */
  async buildVerifyQuoteSignatureIx(
    quote: OffchainQuote,
    opts?: {
      quoteAuthority?: PublicKey;
    }
  ): Promise<TransactionInstruction> {
    const [defaultQuoteAuthority] = this.findQuoteAuthorityPda();
    const quoteAuthority = opts?.quoteAuthority ?? defaultQuoteAuthority;

    return this.program.methods
      .verifyQuoteSignature(quote)
      .accounts({ quoteAuthority })
      .instruction();
  }

  // ============================================================================
  // Private Helpers
  // ============================================================================

  private encodeQuote(quote: OffchainQuote): Buffer {
    try {
      // @ts-ignore
      const idlTypes: Array<any> =
        (this.program.idl && (this.program.idl as any).types) || [];
      const desired = idlTypes.find(
        (t: any) => t && t.name && t.name.toLowerCase() === "offchainquote"
      );
      const typeName = desired ? desired.name : "OffchainQuote";
      return this.program.coder.types.encode(typeName, quote);
    } catch (e) {
      return this.program.coder.types.encode("OffchainQuote", quote);
    }
  }
}
