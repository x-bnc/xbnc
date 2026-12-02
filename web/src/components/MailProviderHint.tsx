import { Callout } from "./ui";
import { t } from "../lib/i18n";

/** Which well-known e-mail provider a mail server name belongs to. */
export function mailProvider(host: string): "gmail" | "microsoft" | "yahoo" | "icloud" | null {
  const h = host.trim().toLowerCase();
  if (!h) return null;
  if (/(^|\.)(gmail|googlemail)\.com$/.test(h) || h === "smtp.google.com") return "gmail";
  if (/(^|\.)(outlook|hotmail|live|office365)\.com$/.test(h)) return "microsoft";
  if (/(^|\.)yahoo\.(com|es|co\.uk)$/.test(h)) return "yahoo";
  if (/(^|\.)(me|mac|icloud)\.com$/.test(h)) return "icloud";
  return null;
}

/**
 * What a well-known provider needs, shown under the server field: most of
 * them do not accept your normal password from other programs.
 */
export function MailProviderHint({ host }: { host: string }) {
  switch (mailProvider(host)) {
    case "gmail":
      return (
        <Callout>
          <strong>{t("Gmail needs an app password.")}</strong>{" "}
          {t(
            "Your Google password does not work here. Turn on 2-Step Verification in your Google account, create an app password at myaccount.google.com/apppasswords and paste its 16 letters as the password. Server smtp.gmail.com, STARTTLS on port 587, and your full Gmail address as the user name and the sender.",
          )}
        </Callout>
      );
    case "microsoft":
      return (
        <Callout kind="warn">
          {t(
            "Outlook.com and Hotmail no longer accept a password (not even an app password) from other programs, so xBNC cannot send through them. Use another provider, for example Gmail with an app password.",
          )}
        </Callout>
      );
    case "yahoo":
      return (
        <Callout>
          {t("Yahoo needs an app password: create it in your Yahoo account, under Account security, and paste it as the password. Server smtp.mail.yahoo.com, TLS on port 465.")}
        </Callout>
      );
    case "icloud":
      return (
        <Callout>
          {t("iCloud needs an app-specific password: create it at account.apple.com, under Sign-In and Security. Server smtp.mail.me.com, STARTTLS on port 587, and your full iCloud address as the user name.")}
        </Callout>
      );
    default:
      return null;
  }
}
