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
import { Polaris, OffchainQuote, OffchainQuoteInput } from "../sdk/src";
import POLARIS_PROTOTYPE_IDL from "../target/idl/polaris_prototype.json";

const DEFAULT_QUOTE_VERSION = 1;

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
  let polaris: Polaris;

  before("initialize program state", async function () {
    this.timeout(60_000);

    // Initialize Polaris SDK
    polaris = new Polaris(connection, POLARIS_PROTOTYPE_IDL as any, programId);

    usdcMint = await createMint(
      connection,
      provider.wallet.payer,
      admin,
      null,
      6
    );

    const [pool] = polaris.findPoolPda(admin, usdcMint);
    const [lpMint] = polaris.findLpMintPda(pool);
    const [poolVault] = polaris.findPoolVaultPda(pool);
    const [quoteAuthorityPda] = polaris.findQuoteAuthorityPda();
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
    const { quote } = polaris.signQuote(quoteInput, quoteSigner);

    // Anchor will throw an AnchorError if failure
    const sig = await program.methods
      .verifyQuoteSignature(quote)
      .accounts({ quoteAuthority })
      .rpc();

    assert.isString(sig);
  });

  it("rejects a tampered quote payload", async () => {
    const quoteInput = buildDummyQuote();
    const { quote } = polaris.signQuote(quoteInput, quoteSigner);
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
    const { quote } = polaris.signQuote(quoteInput, quoteSigner);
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
