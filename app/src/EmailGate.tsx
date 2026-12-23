// The email FM Lens asks for before it opens, once on each computer: the address goes to FM Lens's relay (relay/),
// which keeps FM Lens's email list. The screen also holds the switch for sharing usage and recordings (usage.ts), so
// nothing is shared before the user has seen it.

import { type FormEvent, useState } from "react";
import { emailGiven, rememberEmail } from "./emailGiven";
import { appText } from "./labels";
import { RELAY } from "./report";
import { Button, Hint, Input } from "./ui";
import { setUsageOn } from "./usage";

export { emailGiven };

const text = appText.email;

const SEND_TIMEOUT_MS = 15_000;

/** What the relay answers: `subscribed`, or why not, "invalid" for an address it turns down. */
type Answer = { subscribed?: boolean; error?: string };

async function subscribe(email: string): Promise<Answer> {
  const response = await fetch(`${RELAY}/subscribe`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ email }),
    signal: AbortSignal.timeout(SEND_TIMEOUT_MS),
  });
  return (await response.json()) as Answer;
}

/** The screen in place of the app until the relay has taken an address. */
export function EmailGate({ onGiven }: { onGiven: () => void }) {
  const [email, setEmail] = useState("");
  const [sharing, setSharing] = useState(true);
  const [sending, setSending] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setSending(true);
    setProblem(null);
    try {
      const answer = await subscribe(email);
      if (answer.subscribed) {
        rememberEmail();
        setUsageOn(sharing);
        onGiven();
        return;
      }
      setProblem(answer.error === "invalid" ? text.refused : text.failed);
    } catch {
      setProblem(text.failed);
    }
    setSending(false);
  };

  return (
    <section className="connect">
      <div className="card">
        <h2 id="email-title">{text.title}</h2>
        <p className="muted">{text.intro}</p>
        <form className="email-form" onSubmit={submit}>
          <Input
            type="email"
            name="email_address"
            autoComplete="email"
            spellCheck={false}
            required
            autoFocus
            placeholder="you@example.com"
            aria-labelledby="email-title"
            value={email}
            onChange={(event) => setEmail(event.target.value)}
          />
          <Button variant="primary" type="submit" disabled={sending}>
            {sending ? text.sending : text.button}
          </Button>
        </form>
        <label className="email-usage">
          <Input type="checkbox" checked={sharing} onChange={(event) => setSharing(event.target.checked)} />
          {appText.usageLabel}
        </label>
        <Hint tone="error" role="status">
          {problem}
        </Hint>
      </div>
    </section>
  );
}
