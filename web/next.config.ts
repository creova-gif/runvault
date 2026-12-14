import type { NextConfig } from "next";

// Next 16 defaults to Turbopack, which refuses the cross-root
// `../../docs/design/tokens.css` import in globals.css (design-token
// single source of truth lives outside web/). Scripts pin --webpack
// until tokens move inside the app or Turbopack root is widened.
const nextConfig: NextConfig = {};

export default nextConfig;
