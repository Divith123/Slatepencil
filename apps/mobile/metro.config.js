const { getDefaultConfig } = require("expo/metro-config");
const { createApiProxy } = require("./tooling/dev-api-proxy.cjs");

const config = getDefaultConfig(__dirname);
const enhanceMiddleware = config.server.enhanceMiddleware;
config.server.enhanceMiddleware = (middleware, server) =>
  createApiProxy(
    enhanceMiddleware?.(middleware, server) ?? middleware,
    process.env.EXPO_PUBLIC_API_URL,
  );
const avatarEntry = require.resolve("boring-avatars");
const nativeRuntime = require.resolve("./src/components/people/avatar-jsx-runtime.ts");

// Only translate the avatar package's SVG primitives; the rest of React keeps its own runtime.
config.resolver.resolveRequest = (context, moduleName, platform) => {
  if (
    platform !== "web" &&
    context.originModulePath === avatarEntry &&
    moduleName === "react/jsx-runtime"
  ) {
    return { filePath: nativeRuntime, type: "sourceFile" };
  }
  return context.resolveRequest(context, moduleName, platform);
};

module.exports = config;
