module.exports = {
  preset: "ts-jest",
  testEnvironment: "node",
  roots: ["<rootDir>/test", "<rootDir>/src"],
  testMatch: ["**/*.test.ts"],
  collectCoverageFrom: ["src/**/*.ts", "!src/main.ts", "!src/**/*.module.ts"],
  moduleNameMapper: {
    "^#entity/(.*)$": "<rootDir>/src/entity/$1",
  },
  globals: {
    "ts-jest": {
      tsconfig: {
        rootDir: ".",
        outDir: "dist",
      },
    },
  },
};
