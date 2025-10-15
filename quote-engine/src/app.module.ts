import { Module } from "@nestjs/common";
import { QuotesModule } from "./quotes/quotes.module";
import { SignerModule } from "./signer/signer.module";
import { PricingModule } from "./pricing/pricing.module";
import { SdkModule } from "./sdk/sdk.module";
import polarisIdl from "../../target/idl/polaris_prototype.json";

@Module({
  imports: [
    SignerModule, // Import first to provide WalletService
    SdkModule.forRoot({ idl: polarisIdl }), // Uses WalletService
    PricingModule,
    QuotesModule, // Uses SignerService and Polaris
  ],
})
export class AppModule {}
