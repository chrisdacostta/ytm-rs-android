// Google sign-in for the social profile (spec 002-account-devices).
//
// The app asks the database for a `state`, then opens this page in the browser:
//   1. /google-login?state=…        → off to Google's sign-in, asking only for `openid`.
//   2. /google-login?code=…&state=… → Google sends the person back here. We swap the code
//      for an ID token, keep only Google's stable id for the person (`sub`), and hand it
//      to `social_google_finish`, which joins this device to the profile with that id.
// The app sees the result by polling `social_google_check` with the same state.
//
// Secrets (set in the Supabase dashboard, never in the repository):
//   GOOGLE_CLIENT_ID, GOOGLE_CLIENT_SECRET — a Google Cloud OAuth "Web application" client
//   whose redirect URI is <project URL>/functions/v1/google-login.

const SUPABASE_URL = Deno.env.get("SUPABASE_URL") ?? "";
const SERVICE_KEY = Deno.env.get("SUPABASE_SERVICE_ROLE_KEY") ?? "";
const CLIENT_ID = Deno.env.get("GOOGLE_CLIENT_ID") ?? "";
const CLIENT_SECRET = Deno.env.get("GOOGLE_CLIENT_SECRET") ?? "";
const REDIRECT = `${SUPABASE_URL}/functions/v1/google-login`;

type Lang = "pt" | "en";

const TEXT: Record<string, Record<Lang, [string, string]>> = {
  linked: {
    en: ["You're in", "Your profile is on this device now. You can close this page and go back to the app."],
    pt: ["Pronto", "Seu perfil já está neste aparelho. Pode fechar esta página e voltar ao app."],
  },
  unknown: {
    en: ["No profile yet", "No profile uses this Google account. Go back to the app and create one: it will be tied to this Google account."],
    pt: ["Ainda sem perfil", "Nenhum perfil usa esta conta Google. Volte ao app e crie o seu: ele já fica ligado a esta conta Google."],
  },
  error: {
    en: ["That didn't work", "The sign-in took too long or was already used. Go back to the app and try again."],
    pt: ["Não deu certo", "O login demorou demais ou já foi usado. Volte ao app e tente de novo."],
  },
  cancelled: {
    en: ["Cancelled", "Nothing changed. You can close this page."],
    pt: ["Cancelado", "Nada mudou. Pode fechar esta página."],
  },
  unconfigured: {
    en: ["Not set up yet", "Google sign-in isn't turned on for this server yet. Use a code from another device instead."],
    pt: ["Ainda não configurado", "O login com Google ainda não está ligado neste servidor. Use um código de outro aparelho."],
  },
};

function page(kind: keyof typeof TEXT, lang: Lang, status = 200): Response {
  const [title, body] = TEXT[kind][lang];
  const html = `<!doctype html><html lang="${lang === "pt" ? "pt-BR" : "en"}"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1"><title>${title}</title>
<style>body{margin:0;min-height:100vh;display:grid;place-items:center;background:#0b0b0d;color:#f4f4f5;
font:16px/1.5 system-ui,sans-serif}main{max-width:420px;padding:32px;text-align:center}
h1{font-size:24px;margin:0 0 8px}p{color:#a1a1aa;margin:0}</style></head>
<body><main><h1>${title}</h1><p>${body}</p></main></body></html>`;
  return new Response(html, { status, headers: { "content-type": "text/html; charset=utf-8" } });
}

function language(req: Request): Lang {
  return (req.headers.get("accept-language") ?? "").toLowerCase().startsWith("pt") ? "pt" : "en";
}

// The ID token came straight from Google over TLS, so its payload can be read as is.
function idTokenSub(token: string): string | null {
  try {
    const part = token.split(".")[1].replace(/-/g, "+").replace(/_/g, "/");
    const claims = JSON.parse(atob(part + "=".repeat((4 - (part.length % 4)) % 4)));
    const issuer = claims.iss === "https://accounts.google.com" || claims.iss === "accounts.google.com";
    if (!issuer || claims.aud !== CLIENT_ID || typeof claims.sub !== "string") return null;
    return claims.sub;
  } catch {
    return null;
  }
}

Deno.serve(async (req) => {
  const url = new URL(req.url);
  const lang = language(req);
  const state = url.searchParams.get("state") ?? "";
  if (!/^[0-9a-f]{48}$/.test(state)) return page("error", lang, 400);
  if (!CLIENT_ID || !CLIENT_SECRET || !SERVICE_KEY) return page("unconfigured", lang, 503);
  if (url.searchParams.get("error")) return page("cancelled", lang);

  const code = url.searchParams.get("code");
  if (!code) {
    const google = new URL("https://accounts.google.com/o/oauth2/v2/auth");
    google.search = new URLSearchParams({
      client_id: CLIENT_ID,
      redirect_uri: REDIRECT,
      response_type: "code",
      scope: "openid",
      state,
      prompt: "select_account",
    }).toString();
    return Response.redirect(google.toString(), 302);
  }

  const token = await fetch("https://oauth2.googleapis.com/token", {
    method: "POST",
    headers: { "content-type": "application/x-www-form-urlencoded" },
    body: new URLSearchParams({
      code,
      client_id: CLIENT_ID,
      client_secret: CLIENT_SECRET,
      redirect_uri: REDIRECT,
      grant_type: "authorization_code",
    }),
  });
  if (!token.ok) return page("error", lang, 502);
  const sub = idTokenSub((await token.json()).id_token ?? "");
  if (!sub) return page("error", lang, 502);

  const done = await fetch(`${SUPABASE_URL}/rest/v1/rpc/social_google_finish`, {
    method: "POST",
    headers: {
      "content-type": "application/json",
      apikey: SERVICE_KEY,
      authorization: `Bearer ${SERVICE_KEY}`,
    },
    body: JSON.stringify({ p_state: state, p_sub: sub }),
  });
  if (!done.ok) return page("error", lang, 502);
  const result = await done.json();
  return page(result === "linked" || result === "unknown" ? result : "error", lang);
});
