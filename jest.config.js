export default {
    testEnvironment: 'jsdom',
    roots: ['<rootDir>/resources/js'],
    testMatch: ['**/specs/**/*.test.ts', '**/specs/**/*.test.tsx'],
    setupFilesAfterEnv: ['<rootDir>/resources/js/specs-setup.ts'],
    moduleNameMapper: { '^@/(.*)$': '<rootDir>/resources/js/$1' },
    transformIgnorePatterns: ['node_modules/(?!(@inertiajs|es-toolkit)/)'],
};
