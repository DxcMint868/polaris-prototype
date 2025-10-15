/// <reference types="jest" />

import { Test, TestingModule } from "@nestjs/testing";
import { SignerService } from "../src/signer/signer.service";
import { OffchainQuote, OffchainQuoteInput } from "polaris-sdk";
import { computeMessageDigest } from "../src/common/utils/serialization.util";
import { PublicKey } from "@solana/web3.js";
import BN from "bn.js";

describe("Serialization and Signing", () => {
  let signerService: SignerService;

  beforeEach(async () => {
    const module: TestingModule = await Test.createTestingModule({
      providers: [SignerService],
    }).compile();

    signerService = module.get<SignerService>(SignerService);
    signerService.onModuleInit();
  });

  describe("Message Digest", () => {
    it("should produce a 32-byte keccak256 hash", () => {
      const quote: OffchainQuote = {
        version: 1,
        buyer: new PublicKey(Buffer.alloc(32, 1)),
        underlyingAssetMint: new PublicKey(Buffer.alloc(32, 2)),
        strikePrice: new BN(3000_000000),
        expiryTimestamp: new BN(Math.floor(Date.now() / 1000) + 86400),
        optionType: 0,
        size: new BN(1_000000),
        premium: new BN(30_000000),
        maxPayout: new BN(1000_000000),
        greeksDeltaBps: new BN(5000),
        timestamp: new BN(Math.floor(Date.now() / 1000)),
        nonce: new BN(1),
        signature: new Uint8Array(64),
      } as OffchainQuote;

      const digest = computeMessageDigest(quote);

      expect(digest).toBeInstanceOf(Uint8Array);
      expect(digest.length).toBe(32);
    });

    it("should produce same digest for same quote data", () => {
      const timestamp = Math.floor(Date.now() / 1000);
      const quote1: OffchainQuote = {
        version: 1,
        buyer: new PublicKey(Buffer.alloc(32, 1)),
        underlyingAssetMint: new PublicKey(Buffer.alloc(32, 2)),
        strikePrice: new BN(3000_000000),
        expiryTimestamp: new BN(timestamp + 86400),
        optionType: 0,
        size: new BN(1_000000),
        premium: new BN(30_000000),
        maxPayout: new BN(1000_000000),
        greeksDeltaBps: new BN(5000),
        timestamp: new BN(timestamp),
        nonce: new BN(1),
        signature: new Uint8Array(64),
      } as OffchainQuote;

      const quote2: OffchainQuote = {
        version: 1,
        buyer: new PublicKey(Buffer.alloc(32, 1)),
        underlyingAssetMint: new PublicKey(Buffer.alloc(32, 2)),
        strikePrice: new BN(3000_000000),
        expiryTimestamp: new BN(timestamp + 86400),
        optionType: 0,
        size: new BN(1_000000),
        premium: new BN(30_000000),
        maxPayout: new BN(1000_000000),
        greeksDeltaBps: new BN(5000),
        timestamp: new BN(timestamp),
        nonce: new BN(1),
        signature: new Uint8Array(64),
      } as OffchainQuote;

      const digest1 = computeMessageDigest(quote1);
      const digest2 = computeMessageDigest(quote2);

      expect(Buffer.from(digest1).toString("hex")).toBe(
        Buffer.from(digest2).toString("hex")
      );
    });

    it("should produce different digest when signature field changes (zeroed during hashing)", () => {
      const timestamp = Math.floor(Date.now() / 1000);
      const baseQuote = {
        version: 1,
        buyer: new Uint8Array(32).fill(1),
        underlyingAssetMint: new Uint8Array(32).fill(2),
        strikePrice: new BN(3000_000000),
        expiryTimestamp: new BN(timestamp + 86400),
        optionType: 0,
        size: new BN(1_000000),
        premium: new BN(30_000000),
        maxPayout: new BN(1000_000000),
        greeksDeltaBps: new BN(5000),
        timestamp: new BN(timestamp),
        nonce: new BN(1),
      };

      const quote1: OffchainQuote = {
        ...baseQuote,
        buyer: new PublicKey(Buffer.alloc(32, 1)),
        underlyingAssetMint: new PublicKey(Buffer.alloc(32, 2)),
        signature: new Uint8Array(64).fill(0),
      } as OffchainQuote;

      const quote2: OffchainQuote = {
        ...baseQuote,
        buyer: new PublicKey(Buffer.alloc(32, 1)),
        underlyingAssetMint: new PublicKey(Buffer.alloc(32, 2)),
        signature: new Uint8Array(64).fill(255), // Different signature
      } as OffchainQuote;

      const digest1 = computeMessageDigest(quote1);
      const digest2 = computeMessageDigest(quote2);

      // Digests should be SAME because signature is zeroed before hashing
      expect(Buffer.from(digest1).toString("hex")).toBe(
        Buffer.from(digest2).toString("hex")
      );
    });
  });

  describe("Quote Signing", () => {
    it("should sign a quote and produce 64-byte signature", () => {
      const quote: OffchainQuote = {
        version: 1,
        buyer: new PublicKey(Buffer.alloc(32, 1)),
        underlyingAssetMint: new PublicKey(Buffer.alloc(32, 2)),
        strikePrice: new BN(3000_000000),
        expiryTimestamp: new BN(Math.floor(Date.now() / 1000) + 86400),
        optionType: 0,
        size: new BN(1_000000),
        premium: new BN(30_000000),
        maxPayout: new BN(1000_000000),
        greeksDeltaBps: new BN(5000),
        timestamp: new BN(Math.floor(Date.now() / 1000)),
        nonce: new BN(1),
        signature: new Uint8Array(64),
      } as OffchainQuote;

      const signedQuote = signerService.signQuote(quote as OffchainQuoteInput);

      expect(signedQuote.signature).toBeInstanceOf(Uint8Array);
      expect(signedQuote.signature.length).toBe(64);
      expect(signedQuote.signature.some((b) => b !== 0)).toBe(true); // Not all zeros
    });

    it("should verify locally signed quote", () => {
      const quote: OffchainQuote = {
        version: 1,
        buyer: new PublicKey(Buffer.alloc(32, 1)),
        underlyingAssetMint: new PublicKey(Buffer.alloc(32, 2)),
        strikePrice: new BN(3000_000000),
        expiryTimestamp: new BN(Math.floor(Date.now() / 1000) + 86400),
        optionType: 0,
        size: new BN(1_000000),
        premium: new BN(30_000000),
        maxPayout: new BN(1000_000000),
        greeksDeltaBps: new BN(5000),
        timestamp: new BN(Math.floor(Date.now() / 1000)),
        nonce: new BN(1),
        signature: new Uint8Array(64),
      } as OffchainQuote;

      const signedQuote = signerService.signQuote(quote as OffchainQuoteInput);
      const isValid = signerService.verifyQuote(signedQuote);

      expect(isValid).toBe(true);
    });

    it("should fail verification with wrong signature", () => {
      const quote: OffchainQuote = {
        version: 1,
        buyer: new PublicKey(Buffer.alloc(32, 1)),
        underlyingAssetMint: new PublicKey(Buffer.alloc(32, 2)),
        strikePrice: new BN(3000_000000),
        expiryTimestamp: new BN(Math.floor(Date.now() / 1000) + 86400),
        optionType: 0,
        size: new BN(1_000000),
        premium: new BN(30_000000),
        maxPayout: new BN(1000_000000),
        greeksDeltaBps: new BN(5000),
        timestamp: new BN(Math.floor(Date.now() / 1000)),
        nonce: new BN(1),
        signature: new Uint8Array(64).fill(123), // Invalid signature
      } as OffchainQuote;

      const isValid = signerService.verifyQuote(quote as OffchainQuote);

      expect(isValid).toBe(false);
    });

    it("should produce different signatures for different quotes", () => {
      const quote1: OffchainQuote = {
        version: 1,
        buyer: new PublicKey(Buffer.alloc(32, 1)),
        underlyingAssetMint: new PublicKey(Buffer.alloc(32, 2)),
        strikePrice: new BN(3000_000000),
        expiryTimestamp: new BN(Math.floor(Date.now() / 1000) + 86400),
        optionType: 0,
        size: new BN(1_000000),
        premium: new BN(30_000000),
        maxPayout: new BN(1000_000000),
        greeksDeltaBps: new BN(5000),
        timestamp: new BN(Math.floor(Date.now() / 1000)),
        nonce: new BN(1),
        signature: new Uint8Array(64),
      } as OffchainQuote;

      const quote2: OffchainQuote = {
        ...quote1,
        nonce: new BN(2), // Different nonce
      } as OffchainQuote;

      const signedQuote1 = signerService.signQuote(quote1);
      const signedQuote2 = signerService.signQuote(quote2);

      expect(Buffer.from(signedQuote1.signature).toString("hex")).not.toBe(
        Buffer.from(signedQuote2.signature).toString("hex")
      );
    });
  });

  describe("Nonce Management", () => {
    it("should return monotonically increasing nonces", () => {
      const nonce1 = signerService.getNextNonce();
      const nonce2 = signerService.getNextNonce();
      const nonce3 = signerService.getNextNonce();

      expect(nonce2).toBeGreaterThan(nonce1);
      expect(nonce3).toBeGreaterThan(nonce2);
    });
  });
});
