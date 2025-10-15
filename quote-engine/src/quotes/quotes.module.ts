import { Module } from "@nestjs/common";
import { QuotesController } from "./quotes.controller";
import { QuotesService } from "./quotes.service";
import { SignerModule } from "../signer/signer.module";
import { PricingModule } from "../pricing/pricing.module";

@Module({
  imports: [SignerModule, PricingModule],
  controllers: [QuotesController],
  providers: [QuotesService],
})
export class QuotesModule {}
