import { Module } from "@nestjs/common";
import { SignerService } from "./signer.service";
import { WalletService } from "./wallet.service";

@Module({
  providers: [WalletService, SignerService],
  exports: [SignerService, WalletService],
})
export class SignerModule {}
