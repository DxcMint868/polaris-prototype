import { Controller, Post, Body, Get, Logger } from "@nestjs/common";
import { QuotesService } from "./quotes.service";
import { CreateQuoteRequestDTO } from "../common/dto/create-quote-request";
import { serializeQuoteToJSON } from "../common/utils/quote-serializer.util";

@Controller("quotes")
export class QuotesController {
  private readonly logger = new Logger(QuotesController.name);

  constructor(private readonly quotesService: QuotesService) {}

  /**
   * POST /quotes - Create and sign a new quote
   */
  @Post()
  async createQuote(@Body() request: CreateQuoteRequestDTO) {
    this.logger.log("Received request for quote");
    const quote = await this.quotesService.createQuote(request);
    return serializeQuoteToJSON(quote);
  }

  /**
   * GET /quotes/signer - Get the quote signer public key
   */
  @Get("signer")
  getSigner() {
    return {
      publicKey: this.quotesService.getQuoteSignerPubkey(),
    };
  }

  /**
   * GET /quotes/health - Health check endpoint
   */
  @Get("health")
  health() {
    return {
      status: "ok",
      timestamp: new Date().toISOString(),
      service: "quote-engine",
    };
  }
}
