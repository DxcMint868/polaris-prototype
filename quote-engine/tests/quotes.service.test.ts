import { Test, TestingModule } from "@nestjs/testing";
import { QuotesService } from "../src/quotes/quotes.service";
import { SignerService } from "../src/signer/signer.service";
import { PricingService } from "../src/pricing/pricing.service";
import { CreateQuoteRequestDTO } from "../src/common/dto/create-quote-request";
import { Keypair } from "@solana/web3.js";

describe("QuotesService", () => {
  let service: QuotesService;
  let signerService: SignerService;
  let testBuyer: Keypair;
  let testMint: Keypair;

  beforeEach(async () => {
    const module: TestingModule = await Test.createTestingModule({
      providers: [QuotesService, SignerService, PricingService],
    }).compile();

    service = module.get<QuotesService>(QuotesService);
    signerService = module.get<SignerService>(SignerService);

    await signerService.onModuleInit();

    // Generate test keypairs
    testBuyer = Keypair.generate();
    testMint = Keypair.generate();
  });

  it("should be defined", () => {
    expect(service).toBeDefined();
  });

  describe("createQuote", () => {
    it("should create a valid signed quote", async () => {
      const request: CreateQuoteRequestDTO = {
        buyer: testBuyer.publicKey.toBase58(),
        underlyingMint: testMint.publicKey.toBase58(),
        strikePrice: "3000000000", // 3000 USDC
        expiryTimestamp: Math.floor(Date.now() / 1000) + 86400, // 1 day
        optionType: 0, // Call
        orderSize: "1000000", // 1 contract
      };

      const quote = await service.createQuote(request);

      expect(quote).toBeDefined();
      expect(quote.version).toBe(1);
      expect(quote.buyer).toEqual(testBuyer.publicKey.toBytes());
      expect(quote.optionType).toBe(0);
      expect(quote.signature.length).toBe(64);
      expect(quote.signature.some((b) => b !== 0)).toBe(true);

      // Verify signature
      const isValid = signerService.verifyQuote(quote);
      expect(isValid).toBe(true);
    });

    it("should reject invalid buyer public key", async () => {
      const request: CreateQuoteRequestDTO = {
        buyer: "invalid-pubkey",
        underlyingMint: testMint.publicKey.toBase58(),
        strikePrice: "3000000000",
        expiryTimestamp: Math.floor(Date.now() / 1000) + 86400,
        optionType: 0,
        orderSize: "1000000",
      };

      await expect(service.createQuote(request)).rejects.toThrow();
    });

    it("should reject invalid option type", async () => {
      const request: CreateQuoteRequestDTO = {
        buyer: testBuyer.publicKey.toBase58(),
        underlyingMint: testMint.publicKey.toBase58(),
        strikePrice: "3000000000",
        expiryTimestamp: Math.floor(Date.now() / 1000) + 86400,
        optionType: 5 as any, // Invalid
        orderSize: "1000000",
      };

      await expect(service.createQuote(request)).rejects.toThrow(
        "Option type must be 0 (Call) or 1 (Put)"
      );
    });

    it("should reject past expiry timestamp", async () => {
      const request: CreateQuoteRequestDTO = {
        buyer: testBuyer.publicKey.toBase58(),
        underlyingMint: testMint.publicKey.toBase58(),
        strikePrice: "3000000000",
        expiryTimestamp: Math.floor(Date.now() / 1000) - 86400, // Past
        optionType: 0,
        orderSize: "1000000",
      };

      await expect(service.createQuote(request)).rejects.toThrow(
        "Expiry timestamp must be in the future"
      );
    });

    it("should create different nonces for sequential quotes", async () => {
      const request: CreateQuoteRequestDTO = {
        buyer: testBuyer.publicKey.toBase58(),
        underlyingMint: testMint.publicKey.toBase58(),
        strikePrice: "3000000000",
        expiryTimestamp: Math.floor(Date.now() / 1000) + 86400,
        optionType: 0,
        orderSize: "1000000",
      };

      const quote1 = await service.createQuote(request);
      const quote2 = await service.createQuote(request);
      const quote3 = await service.createQuote(request);

      expect(quote1.nonce.toString()).not.toBe(quote2.nonce.toString());
      expect(quote2.nonce.toString()).not.toBe(quote3.nonce.toString());
      expect(quote1.nonce.lt(quote2.nonce)).toBe(true);
      expect(quote2.nonce.lt(quote3.nonce)).toBe(true);
    });

    it("should calculate premium and max payout", async () => {
      const request: CreateQuoteRequestDTO = {
        buyer: testBuyer.publicKey.toBase58(),
        underlyingMint: testMint.publicKey.toBase58(),
        strikePrice: "3000000000",
        expiryTimestamp: Math.floor(Date.now() / 1000) + 86400,
        optionType: 0,
        orderSize: "1000000",
      };

      const quote = await service.createQuote(request);

      expect(quote.premium.toNumber()).toBeGreaterThan(0);
      expect(quote.maxPayout.toNumber()).toBeGreaterThan(0);
    });
  });

  describe("getQuoteAuthority", () => {
    it("should return base58 public key", () => {
      const authority = service.getQuoteSignerPubkey();

      expect(authority).toBeDefined();
      expect(typeof authority).toBe("string");
      expect(authority.length).toBeGreaterThan(30); // Base58 pubkey length
    });
  });
});
