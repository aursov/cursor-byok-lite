import { useEffect, useState } from "react";
import { api, type ExternalApiSettings } from "../../shared/api";
import { Button } from "../../shared/ui/Button";
import { FormField, SecretTextInput } from "../../shared/ui/FormControls";
import { Switch } from "../../shared/ui/Switch";
import { TitledCard } from "../../shared/ui/TitledCard";
import { useMessage } from "../../shared/ui/message";
import styles from "./ExternalApiSettingsCard.module.scss";

export function ExternalApiSettingsCard({ servicePort }: { servicePort: number }) {
  const message = useMessage();
  const [saved, setSaved] = useState<ExternalApiSettings | null>(null);
  const [enabled, setEnabled] = useState(false);
  const [apiKey, setApiKey] = useState("");
  const [editing, setEditing] = useState(false);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    void api.externalApiSettings().then((settings) => {
      setSaved(settings);
      setEnabled(settings.enabled);
      setApiKey("");
    }).catch((cause: unknown) => message(cause instanceof Error ? cause.message : String(cause)));
  }, [message]);

  const edit = () => {
    if (!saved) return;
    setEnabled(saved.enabled);
    setApiKey("");
    setEditing(true);
  };

  const cancel = () => {
    if (saved) setEnabled(saved.enabled);
    setApiKey("");
    setEditing(false);
  };

  const save = async () => {
    try {
      setSaving(true);
      const settings = await api.setExternalApiSettings({
        enabled,
        api_key: apiKey.trim() || undefined,
      });
      setSaved(settings);
      setEnabled(settings.enabled);
      setApiKey("");
      setEditing(false);
      message(t("External API settings saved"));
    } catch (cause) {
      message(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setSaving(false);
    }
  };

  const address = `http://127.0.0.1:${servicePort}/byok/v1`;
  const action = editing ? (
    <div className={styles.actionGroup}>
      <Button size="small" disabled={saving} onClick={cancel}>{t("Cancel")}</Button>
      <Button variant="primary" size="small" disabled={saving} onClick={() => void save()}>
        {saving ? t("Saving…") : t("Save")}
      </Button>
    </div>
  ) : (
    <button type="button" className={styles.headerAction} disabled={!saved} onClick={edit}>
      {t("Edit")}
    </button>
  );

  return <TitledCard title={t("External API")} action={action}>
    <div className={styles.content}>
      {editing ? <>
        <div className={styles.row}>
          <div className={styles.description}>
            <strong>{t("Enable external API")}</strong>
            <small>{t("Allow local apps to call configured models, including plugin models, with an API key.")}</small>
          </div>
          <Switch
            label={t("Enable external API")}
            checked={enabled}
            disabled={!saved || saving}
            onChange={setEnabled}
          />
        </div>
        <FormField
          label={t("API key")}
          hint={saved?.has_api_key ? t("Leave blank to keep the current API key") : t("All external requests must provide this key when enabled.")}
        >
          <SecretTextInput
            value={apiKey}
            autoComplete="off"
            disabled={!saved || saving}
            placeholder={saved?.has_api_key ? t("Leave blank to keep the current API key") : ""}
            onChange={(event) => setApiKey(event.target.value)}
          />
        </FormField>
      </> : <>
        <div className={styles.row}>
          <strong>{t("Status")}</strong>
          <span className={styles.value}>{saved ? (saved.enabled ? t("Enabled") : t("Disabled")) : t("Loading")}</span>
        </div>
        <div className={styles.row}>
          <strong>{t("API key")}</strong>
          <span className={styles.value}>{saved ? (saved.has_api_key ? t("Configured") : t("Not configured")) : t("Loading")}</span>
        </div>
      </>}
      <div className={styles.address}>
        <strong>{t("Base URL")}</strong>
        <code>{address}</code>
      </div>
    </div>
  </TitledCard>;
}
