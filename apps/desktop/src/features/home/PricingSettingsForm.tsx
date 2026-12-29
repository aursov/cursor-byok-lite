import type { TokenPricingSettings } from "../../shared/api";
import { FormField, TextInput } from "../../shared/ui/FormControls";
import styles from "./PricingSettingsForm.module.scss";

export type PricingDraft = {
  input_per_million: string;
  output_per_million: string;
  cache_read_per_million: string;
  cache_write_per_million: string;
};

export function toPricingDraft(pricing: TokenPricingSettings): PricingDraft {
  return {
    input_per_million: String(pricing.input_per_million),
    output_per_million: String(pricing.output_per_million),
    cache_read_per_million: String(pricing.cache_read_per_million),
    cache_write_per_million: String(pricing.cache_write_per_million),
  };
}

function parsePrice(value: string, label: string) {
  const price = Number(value);
  if (!Number.isFinite(price) || price < 0) {
    throw new Error(t("{label} must be a non-negative number", { label }));
  }
  return price;
}

export function parsePricingDraft(draft: PricingDraft): TokenPricingSettings {
  return {
    input_per_million: parsePrice(draft.input_per_million, t("Input price")),
    output_per_million: parsePrice(draft.output_per_million, t("Output price")),
    cache_read_per_million: parsePrice(draft.cache_read_per_million, t("Cache read price")),
    cache_write_per_million: parsePrice(draft.cache_write_per_million, t("Cache write price")),
  };
}

export function PricingSettingsForm({
  draft,
  onChange,
}: {
  draft: PricingDraft;
  onChange: (draft: PricingDraft) => void;
}) {
  return (
    <div className={styles.form}>
      <small>{t("Token unit prices used for the home page estimated value. Unit: USD per million tokens.")}</small>
      <FormField label={t("Input price ($/1M)")}>
        <TextInput
          type="number"
          min={0}
          step="any"
          value={draft.input_per_million}
          onChange={(event) => onChange({ ...draft, input_per_million: event.target.value })}
        />
      </FormField>
      <FormField label={t("Output price ($/1M)")}>
        <TextInput
          type="number"
          min={0}
          step="any"
          value={draft.output_per_million}
          onChange={(event) => onChange({ ...draft, output_per_million: event.target.value })}
        />
      </FormField>
      <FormField label={t("Cache read price ($/1M)")}>
        <TextInput
          type="number"
          min={0}
          step="any"
          value={draft.cache_read_per_million}
          onChange={(event) => onChange({ ...draft, cache_read_per_million: event.target.value })}
        />
      </FormField>
      <FormField label={t("Cache write price ($/1M)")}>
        <TextInput
          type="number"
          min={0}
          step="any"
          value={draft.cache_write_per_million}
          onChange={(event) => onChange({ ...draft, cache_write_per_million: event.target.value })}
        />
      </FormField>
    </div>
  );
}
