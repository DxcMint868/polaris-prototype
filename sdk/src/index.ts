// Main SDK class
export { Polaris } from "./polaris";

// Type definitions
export * from "./types";

// Utility functions
export * from "./utils";

// Constants
export * from "./constants";

// Export the embedded IDL (prebuilt into src/idl by the prebuild script)
export { default as POLARIS_IDL } from "./idl/polaris_prototype.json";
