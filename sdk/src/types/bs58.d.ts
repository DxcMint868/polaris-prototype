declare module "bs58" {
  // To temporarily fix the "'error TS2688: Cannot find type definition file for 'bs58'." error when compiling tsc.
  function encode(input: Uint8Array | Buffer | number[] | string): string;
  function decode(input: string): Uint8Array;

  namespace bs58 {}
  export { encode, decode };
  export default bs58;
}
