import { defineProviderPlugin } from "cursor-byok:plugin";
import { grokDeviceOAuth } from "./oauth.ts";
import { grokProvider } from "./provider.ts";
import { credentialImport, presentAccount, refreshAccount, RESOURCE_TYPE } from "./resources.ts";
import zhCN from "./locales/zh-CN.json" with { type: "json" };

export default defineProviderPlugin({
  providers: [grokProvider],
  resources: [{
    type: RESOURCE_TYPE,
    displayName: { "en-US": "Grok accounts", "zh-CN": zhCN.grokAccounts },
    add: [grokDeviceOAuth],
    import: credentialImport,
    present: presentAccount,
    refresh: refreshAccount,
  }],
});
