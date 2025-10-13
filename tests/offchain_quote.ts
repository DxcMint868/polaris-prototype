import * as anchor from "@coral-xyz/anchor";
import { BN, Program } from "@coral-xyz/anchor";
import {
  Keypair,
  PublicKey,
  SystemProgram,
  SYSVAR_RENT_PUBKEY,
} from "@solana/web3.js";
import { TOKEN_PROGRAM_ID, createMint } from "@solana/spl-token";
import { assert } from "chai";
import {
  OffchainQuote,
  OffchainQuoteInput,
  signQuote as sdkSignQuote,
} from "../sdk/src";
import POLARIS_PROTOTYPE_IDL from "../target/idl/polaris_prototype.json";

const DEFAULT_QUOTE_VERSION = 1;

function findPoolPda(
  admin: PublicKey,
  usdcMint: PublicKey
): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("pool"), admin.toBuffer(), usdcMint.toBuffer()],
    new PublicKey((POLARIS_PROTOTYPE_IDL as any).address)
  );
}

function findLpMintPda(pool: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("lp_token_mint"), pool.toBuffer()],
    new PublicKey((POLARIS_PROTOTYPE_IDL as any).address)
  );
}

function findPoolVaultPda(pool: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("pool_vault"), pool.toBuffer()],
    new PublicKey((POLARIS_PROTOTYPE_IDL as any).address)
  );
}

function findQuoteAuthorityPda(programId: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync(
    [Buffer.from("quote_authority")],
    programId
  );
}

describe("verify_quote_signature", () => {
  anchor.setProvider(anchor.AnchorProvider.env());
  const provider = anchor.getProvider() as anchor.AnchorProvider;
  const programId = new PublicKey((POLARIS_PROTOTYPE_IDL as any).address);
  const program = new Program(POLARIS_PROTOTYPE_IDL as any, provider);
  const connection = provider.connection;
  const admin = provider.wallet.publicKey;
  const quoteSigner = Keypair.generate();
  const treasury = Keypair.generate();
  const operations = Keypair.generate();
  let usdcMint: PublicKey;
  let quoteAuthority: PublicKey;

  before("initialize program state", async function () {
    this.timeout(60_000);

    usdcMint = await createMint(
      connection,
      provider.wallet.payer,
      admin,
      null,
      6
    );

    const [pool] = findPoolPda(admin, usdcMint);
    const [lpMint] = findLpMintPda(pool);
    const [poolVault] = findPoolVaultPda(pool);
    const [quoteAuthorityPda] = findQuoteAuthorityPda(programId);
    quoteAuthority = quoteAuthorityPda;

    await program.methods
      .initializePool()
      .accounts({
        pool,
        lpMint,
        poolVault,
        quoteAuthority,
        usdcMint,
        treasury: treasury.publicKey,
        operations: operations.publicKey,
        quoteSigner: quoteSigner.publicKey,
        admin,
        systemProgram: SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
        rent: SYSVAR_RENT_PUBKEY,
      })
      .rpc();
  });

  function buildDummyQuote(
    overrides: Partial<OffchainQuoteInput> = {}
  ): OffchainQuoteInput {
    const now = Math.floor(Date.now() / 1000);
    return {
      version: DEFAULT_QUOTE_VERSION,
      buyer: admin,
      underlyingAssetMint: usdcMint,
      strikePrice: new BN(100_000_000),
      expiryTimestamp: new BN(now + 3600),
      optionType: 0,
      size: new BN(1_000_000),
      premium: new BN(50_000),
      maxPayout: new BN(750_000_000),
      greeksDeltaBps: new BN(5_000),
      timestamp: new BN(now),
      nonce: new BN(1),
      ...overrides,
    };
  }

  it("accepts a valid off-chain signature", async () => {
    const quoteInput = buildDummyQuote();
    // Debug: dump IDL types and coder registered types to diagnose Unknown type errors
    try {
      console.log(
        "IDL types:",
        program.idl && (program.idl as any).types
          ? (program.idl as any).types.map((t: any) => t.name)
          : "no types in idl"
      );
    } catch (e) {
      console.log("Failed reading program.idl.types", e);
    }
    try {
      const coderTypes =
        program.coder &&
        (program.coder as any).types &&
        (program.coder as any).types._types
          ? Object.keys((program.coder as any).types._types)
          : Object.keys((program.coder as any).types || {});
      console.log("Coder registered types:", coderTypes);
    } catch (e) {
      console.log("Failed reading program.coder.types", e);
    }
    const { quote } = sdkSignQuote(program, quoteInput, quoteSigner);

    // Anchor will throw an AnchorError if failure
    const sig = await program.methods
      .verifyQuoteSignature(quote)
      .accounts({ quoteAuthority })
      .rpc();

    assert.isString(sig);
  });

  it("rejects a tampered quote payload", async () => {
    const quoteInput = buildDummyQuote();
    const { quote } = sdkSignQuote(program, quoteInput, quoteSigner);
    const tamperedQuote: OffchainQuote = {
      ...quote,
      premium: quote.premium.add(new BN(1)),
    };

    try {
      await program.methods
        .verifyQuoteSignature(tamperedQuote)
        .accounts({ quoteAuthority })
        .rpc();
      assert.fail("Expected InvalidSignature AnchorError");
    } catch (err: any) {
      if (err?.error?.errorCode?.code) {
        assert.equal(err.error.errorCode.code, "InvalidSignature");
      } else {
        assert.include(String(err), "Invalid quote signature");
      }
    }
  });

  it("rejects a corrupted signature", async () => {
    const quoteInput = buildDummyQuote();
    const { quote } = sdkSignQuote(program, quoteInput, quoteSigner);
    const corruptedSignature = Uint8Array.from(quote.signature);
    corruptedSignature[0] = (corruptedSignature[0] + 1) % 256;

    const corruptedQuote: OffchainQuote = {
      ...quote,
      signature: Array.from(corruptedSignature),
    };

    try {
      await program.methods
        .verifyQuoteSignature(corruptedQuote)
        .accounts({ quoteAuthority })
        .rpc();
      assert.fail("Expected InvalidSignature AnchorError");
    } catch (err: any) {
      if (err?.error?.errorCode?.code) {
        assert.equal(err.error.errorCode.code, "InvalidSignature");
      } else {
        assert.include(String(err), "Invalid quote signature");
      }
    }
  });
});
