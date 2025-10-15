import { Injectable, Logger } from '@nestjs/common';
import BN from 'bn.js';
import { OptionType } from '../common/dto/create-quote-request';

/**
 * Pricing service - implements options pricing models (e.g., Black-Scholes)
 * For MVP, uses simplified placeholder logic.
 */
@Injectable()
export class PricingService {
  private readonly logger = new Logger(PricingService.name);

  /**
   * Calculate option premium based on parameters.
   * TODO: Implement proper Black-Scholes or other pricing model.
   * 
   * @returns premium in USDC micro-units (1 USDC = 1_000_000)
   */
  calculatePremium(params: {
    strikePrice: BN;
    size: BN;
    optionType: number;
    expiryTimestamp: number;
    underlyingMint: string;
  }): BN {
    // Placeholder: 1% of notional value as premium
    // notional = strike_price * size / ORDER_SIZE_SCALE
    // premium = notional * 0.01
    
    const ORDER_SIZE_SCALE = new BN(1_000_000);
    const notional = params.strikePrice.mul(params.size).div(ORDER_SIZE_SCALE);
    const premium = notional.div(new BN(100)); // 1%

    this.logger.debug(`Calculated premium: ${premium.toString()} micro-USDC`);
    return premium;
  }

  /**
   * Calculate max payout (risk for the pool)
   * For a call: max_payout could be theoretical infinity, so we cap it
   * For a put: max_payout = strike_price * size / ORDER_SIZE_SCALE
   * 
   * @returns max payout in USDC micro-units
   */
  calculateMaxPayout(params: {
    strikePrice: BN;
    size: BN;
    optionType: number;
  }): BN {
    const ORDER_SIZE_SCALE = new BN(1_000_000);
    
    if (params.optionType === OptionType.Call) {
      // Put: max payout = strike * size
      return params.strikePrice.mul(params.size).div(ORDER_SIZE_SCALE);
    } else {
      // Call: cap at 10x strike for risk management
      return params.strikePrice.mul(params.size).mul(new BN(10)).div(ORDER_SIZE_SCALE);
    }
  }

  /**
   * Calculate option delta (rate of change of option price vs underlying)
   * Delta is in basis points where 10000 = 1.0
   * 
   * @returns delta in basis points (signed i64)
   */
  calculateDelta(params: {
    strikePrice: BN;
    optionType: number;
    expiryTimestamp: number;
  }): BN {
    // Placeholder: simplified delta
    // Call options: delta around 0.5 (5000 bps)
    // Put options: delta around -0.5 (-5000 bps)
    
    if (params.optionType === 0) {
      return new BN(5000); // 0.5 for calls
    } else {
      return new BN(-5000); // -0.5 for puts
    }
  }
}
