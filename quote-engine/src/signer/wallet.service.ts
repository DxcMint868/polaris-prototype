import { Injectable, Logger, OnModuleInit } from "@nestjs/common";
import { Keypair } from "@solana/web3.js";

/**
 * Manages the quote authority keypair
 * Shared between SignerService and SDK wallet
 */
@Injectable()
export class WalletService implements OnModuleInit {
  private readonly logger = new Logger(WalletService.name);
  private keypair!: Keypair;

  onModuleInit() {
    // TODO: Load from secure key management (KMS, Vault, HSM)
    // For now, load from env
    const secretKeyEnv = process.env["QUOTE_AUTHORITY_SECRET_KEY"];

    if (secretKeyEnv) {
      // Load from JSON array
      try {
        const secretKeyBytes = JSON.parse(secretKeyEnv);
        this.keypair = Keypair.fromSecretKey(Uint8Array.from(secretKeyBytes));
        this.logger.log("Loaded quote authority keypair from environment");
      } catch (e) {
        this.logger.warn(
          "Failed to parse QUOTE_AUTHORITY_SECRET_KEY, generating new keypair"
        );
        this.keypair = Keypair.generate();
      }
    } else {
      this.logger.warn(
        "No QUOTE_AUTHORITY_SECRET_KEY found, generating new keypair"
      );
      this.keypair = Keypair.generate();
    }

    this.logger.log(
      `Quote Authority Public Key: ${this.keypair.publicKey.toBase58()}`
    );
  }

  getKeypair(): Keypair {
    return this.keypair;
  }

  getPublicKey(): Uint8Array {
    return this.keypair.publicKey.toBytes();
  }

  getPublicKeyBase58(): string {
    return this.keypair.publicKey.toBase58();
  }
}
