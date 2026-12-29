import { defineProviderPlugin } from "cursor-byok:plugin";
import { antigravityAuthorizationCodeOAuth } from "./oauth.ts";
import { antigravityProvider } from "./provider.ts";
import { credentialImport, presentAccount, refreshAccount, RESOURCE_TYPE } from "./resources.ts";
import zhCN from "./locales/zh-CN.json" with { type: "json" };

export default defineProviderPlugin({
  providers: [antigravityProvider],
  resources: [{
    type: RESOURCE_TYPE,
    displayName: {
      "en-US": "Google accounts & API keys",
      "zh-CN": zhCN.googleAccountsAndApiKeys,
    },
    add: [antigravityAuthorizationCodeOAuth],
    import: credentialImport,
    present: presentAccount,
    refresh: refreshAccount,
  }],
});
