import { DynamicModule, Module, Provider } from "@nestjs/common";
import { Connection } from "@solana/web3.js";
import { Polaris } from "polaris-sdk";

export const POLARIS_TOKEN = "POLARIS_CLIENT";

export interface SdkModuleOptions {
  idl: any;
}

@Module({})
export class SdkModule {
  static forRoot(options: SdkModuleOptions): DynamicModule {
    const provider: Provider = {
      provide: POLARIS_TOKEN,
      useFactory: () => {
        const rpcUrl =
          process.env["ANCHOR_PROVIDER_URL"] || "http://localhost:8899";
        const connection = new Connection(rpcUrl, "confirmed");

        return new Polaris(connection, options.idl);
      },
    };

    return {
      module: SdkModule,
      global: true, // Make it global so other modules can access it
      providers: [provider],
      exports: [provider],
    };
  }
}
