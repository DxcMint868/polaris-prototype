# Quote Engine

Off-chain quote engine for Polaris DeFi Options Protocol. This service generates and signs option quotes that can be verified on-chain by the Solana program.

## Architecture

The quote engine is a NestJS microservice with the following modules:

- **Quotes Module**: HTTP API for quote generation
- **Signer Module**: Ed25519 key management and signing
- **Pricing Module**: Options pricing models (Black-Scholes, etc.)
- **Common**: Shared DTOs, entities, and utilities

## Key Features

- **Exact serialization parity** with on-chain Rust struct using Borsh
- **Keccak-256 hashing** matching Solana's keccak implementation
- **Ed25519 signatures** verifiable on-chain
- **Monotonic nonces** to prevent replay attacks
- **Quote validation** (expiry, option types, public keys)
- **Local signature verification** before returning quotes

## Installation

```bash
yarn install
```

## Configuration

Copy `.env.example` to `.env` and configure:

```bash
cp .env.example .env
```

Key configuration:

- `PORT`: HTTP server port (default: 3000)
- `QUOTE_AUTHORITY_SECRET_KEY`: Ed25519 secret key as JSON array (leave empty for dev keypair generation)

## Running

### Development mode

```bash
yarn start:dev
```

### Production mode

```bash
yarn build
yarn start
```

## API Endpoints

### POST /quotes

Create and sign a new option quote.

**Request body:**

```json
{
  "buyer": "BuyerPublicKey...",
  "underlyingMint": "UnderlyingMintPublicKey...",
  "strikePrice": "3000000000",
  "expiryTimestamp": 1735689600,
  "optionType": 0,
  "size": "1000000"
}
```

**Response:**

```json
{
  "version": 1,
  "buyer": "BuyerPublicKey...",
  "underlyingMint": "UnderlyingMintPublicKey...",
  "strikePrice": "3000000000",
  "expiryTimestamp": "1735689600",
  "optionType": 0,
  "size": "1000000",
  "premium": "30000000",
  "maxPayout": "30000000000",
  "greeksDeltaBps": "5000",
  "timestamp": "1735603200",
  "nonce": "1",
  "signature": "base64EncodedSignature..."
}
```

### GET /quotes/authority

Get the quote authority public key.

**Response:**

```json
{
  "publicKey": "QuoteAuthorityPublicKey..."
}
```

### GET /quotes/health

Health check endpoint.

## Testing

```bash
# Run all tests
yarn test

# Watch mode
yarn test:watch

# Coverage
yarn test:cov
```

## Project Structure

```
quote-engine/
├── src/
│   ├── main.ts                 # Application entry point
│   ├── app.module.ts           # Root module
│   ├── common/
│   │   ├── dto/                # Data transfer objects
│   │   ├── entities/           # Domain entities
│   │   └── utils/              # Serialization utilities
│   ├── quotes/                 # Quotes module
│   │   ├── quotes.controller.ts
│   │   ├── quotes.service.ts
│   │   └── quotes.module.ts
│   ├── signer/                 # Signing module
│   │   ├── signer.service.ts
│   │   └── signer.module.ts
│   └── pricing/                # Pricing module
│       ├── pricing.service.ts
│       └── pricing.module.ts
├── test/                       # Tests
│   ├── serialization.test.ts
│   └── quotes.service.test.ts
├── package.json
├── tsconfig.json
└── jest.config.js
```

## On-Chain Integration

The signed quotes from this service are designed to be submitted to the Polaris Solana program via the `buy_option` instruction. The on-chain program will:

1. Deserialize the quote using Borsh (matching serialization)
2. Compute the message digest (Keccak-256 with zeroed signature)
3. Verify the Ed25519 signature against the quote authority pubkey
4. Validate quote freshness (timestamp within 5 minutes)
5. Validate nonce to prevent replay attacks

## Security Considerations

### Production Deployment

- **Key Management**: Use HSM or KMS (AWS KMS, HashiCorp Vault) for private key storage
- **Nonce Storage**: Use persistent storage (PostgreSQL, Redis) with atomic increments
- **Rate Limiting**: Implement API rate limits per client
- **Authentication**: Add API key or JWT authentication
- **Monitoring**: Add Prometheus metrics and alerting
- **Key Rotation**: Implement quote authority key rotation process

### Development

The service generates a new Ed25519 keypair on startup if `QUOTE_AUTHORITY_SECRET_KEY` is not provided. This is for development only.

## Next Steps

- [ ] Implement proper Black-Scholes pricing model
- [ ] Add persistent nonce storage (PostgreSQL/Redis)
- [ ] Add authentication middleware
- [ ] Integrate with market data feeds
- [ ] Add Prometheus metrics
- [ ] Add Docker deployment
- [ ] Add key rotation mechanism
- [ ] Add end-to-end test with local Solana validator
- [ ] Add load testing

## License

MIT
