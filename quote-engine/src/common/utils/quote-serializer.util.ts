import { OffchainQuote } from "polaris-sdk";

/**
 * Serialize an SDK OffchainQuote to a JSON-friendly object
 * Converts PublicKey to base58 strings and BN to decimal strings
 */
export function serializeQuoteToJSON(quote: OffchainQuote): any {
  return {
    version: quote.version,
    buyer: quote.buyer.toBase58(),
    underlyingAssetMint: quote.underlyingAssetMint.toBase58(),
    strikePrice: quote.strikePrice.toString(),
    expiryTimestamp: quote.expiryTimestamp.toString(),
    optionType: quote.optionType,
    size: quote.size.toString(),
    premium: quote.premium.toString(),
    maxPayout: quote.maxPayout.toString(),
    greeksDeltaBps: quote.greeksDeltaBps.toString(),
    timestamp: quote.timestamp.toString(),
    nonce: quote.nonce.toString(),
    signature: Buffer.from(quote.signature).toString("base64"),
  };
}
