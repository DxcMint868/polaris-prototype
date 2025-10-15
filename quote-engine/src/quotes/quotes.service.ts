import { Injectable, Logger, BadRequestException } from "@nestjs/common";
import { PublicKey } from "@solana/web3.js";
import { OffchainQuote, OffchainQuoteInput } from "polaris-sdk";
import { CreateQuoteRequestDTO } from "../common/dto/create-quote-request";
import { SignerService } from "../signer/signer.service";
import { PricingService } from "../pricing/pricing.service";
import BN from "bn.js";

@Injectable()
export class QuotesService {
  private readonly logger = new Logger(QuotesService.name);

  constructor(
    private readonly signerService: SignerService,
    private readonly pricingService: PricingService
  ) {}

  /**
   * Create and sign a quote based on request parameters
   */
  async createQuote(request: CreateQuoteRequestDTO): Promise<OffchainQuote> {
    this.logger.log(`Creating quote for buyer: ${request.buyer}`);

    // Validate and parse inputs
    let buyerPubkey: PublicKey;
    let underlyingAssetMintPubkey: PublicKey;

    try {
      buyerPubkey = new PublicKey(request.buyer);
      underlyingAssetMintPubkey = new PublicKey(request.underlyingMint);
    } catch (e) {
      throw new BadRequestException("Invalid public key format");
    }

    const strikePrice = new BN(request.strikePrice);
    const size = new BN(request.orderSize);

    // Validate option type
    if (request.optionType !== 0 && request.optionType !== 1) {
      throw new BadRequestException("Option type must be 0 (Call) or 1 (Put)");
    }

    // Validate expiry is in the future
    const currentTime = Math.floor(Date.now() / 1000);
    if (request.expiryTimestamp <= currentTime) {
      throw new BadRequestException("Expiry timestamp must be in the future");
    }

    // Calculate pricing parameters
    const premium = this.pricingService.calculatePremium({
      strikePrice,
      size,
      optionType: request.optionType,
      expiryTimestamp: request.expiryTimestamp,
      underlyingMint: request.underlyingMint,
    });

    const maxPayout = this.pricingService.calculateMaxPayout({
      strikePrice,
      size,
      optionType: request.optionType,
    });

    const greeksDeltaBps = this.pricingService.calculateDelta({
      strikePrice,
      optionType: request.optionType,
      expiryTimestamp: request.expiryTimestamp,
    });

    // Create unsigned quote
    const nonce = this.signerService.getNextNonce();
    const timestamp = currentTime;

    const unsignedQuote: OffchainQuoteInput = {
      version: 1,
      buyer: buyerPubkey,
      underlyingAssetMint: underlyingAssetMintPubkey,
      strikePrice,
      expiryTimestamp: new BN(request.expiryTimestamp),
      optionType: request.optionType,
      size,
      premium,
      maxPayout,
      greeksDeltaBps,
      timestamp: new BN(timestamp),
      nonce: new BN(nonce),
      signature: new Uint8Array(64), // Will be filled by signer
    };

    // Sign the quote using signer service which delegates to Polaris SDK
    const signedQuote = this.signerService.signQuote(unsignedQuote);

    // Verify signature locally via signer service
    const isValid = this.signerService.verifyQuote(signedQuote);
    if (!isValid) {
      this.logger.error("Failed to verify locally signed quote");
      throw new Error("Quote signature verification failed");
    }

    this.logger.log(
      `Successfully created and signed quote with nonce ${nonce}`
    );

    return signedQuote;
  }

  /**
   * Get quote signer public key (for clients to verify signatures)
   */
  getQuoteSignerPubkey(): string {
    return this.signerService.getPublicKeyBase58();
  }
}
