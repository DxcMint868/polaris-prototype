import { Inject, Injectable, Logger, OnModuleInit } from "@nestjs/common";
import { OffchainQuote, OffchainQuoteInput, Polaris } from "polaris-sdk";
import { POLARIS_TOKEN } from "../sdk/sdk.module";
import { WalletService } from "./wallet.service";

@Injectable()
export class SignerService implements OnModuleInit {
  private readonly logger = new Logger(SignerService.name);
  private nonce: number = 0;

  constructor(
    @Inject(POLARIS_TOKEN)
    private readonly polaris: Polaris,
    private readonly walletService: WalletService
  ) {}

  onModuleInit() {
    // TODO: Load nonce from persistent store (DB/Redis)
    this.nonce = Date.now(); // Use timestamp as initial nonce
  }

  /**
   * Get the quote authority's public key
   */
  getPublicKey(): Uint8Array {
    return this.walletService.getPublicKey();
  }

  /**
   * Get the quote authority's public key as base58 string
   */
  getPublicKeyBase58(): string {
    return this.walletService.getPublicKeyBase58();
  }

  /**
   * Get next monotonic nonce (thread-safe increment)
   */
  getNextNonce(): number {
    // TODO: write atomic DB increment to store or use distributed counter (Redis INCR)
    return ++this.nonce;
  }

  /**
   * Sign a quote by computing its message digest and producing an Ed25519 signature
   */
  signQuote(quote: OffchainQuoteInput): OffchainQuote {
    const signed = this.polaris.signQuote(quote, this.walletService.getKeypair());

    this.logger.debug(`Signed quote with nonce ${quote.nonce?.toString()}`);

    return signed.quote;
  }

  /**
   * Verify a quote signature locally (for testing purpose)
   */
  verifyQuote(quote: OffchainQuote): boolean {
    // Use Polaris SDK's local verification to ensure hashing/encoding matches the SDK
    return this.polaris.verifyQuoteSignatureLocal(
      quote,
      this.walletService.getKeypair().publicKey
    );
  }
}
