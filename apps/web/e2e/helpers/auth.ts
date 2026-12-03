import { createHmac } from "node:crypto";
import type { Page } from "@playwright/test";

export const E2E_USER_ID = "11111111-1111-4111-8111-111111111111";
export const E2E_USER_EMAIL = "e2e_user@hackforge.dev";
export const E2E_JWT_SECRET =
  process.env.E2E_JWT_SECRET ??
  "hackforge_e2e_local_jwt_secret_32_bytes_minimum!!";
export const E2E_JWT_ISSUER = "https://test.supabase.co/auth/v1";
export const E2E_JWT_AUDIENCE = "authenticated";

function base64UrlEncode(input: string | Buffer): string {
  return Buffer.from(input)
    .toString("base64")
    .replace(/=/g, "")
    .replace(/\+/g, "-")
    .replace(/\//g, "_");
}

export function createE2EJwt(userId = E2E_USER_ID): string {
  const now = Math.floor(Date.now() / 1000);
  const header = base64UrlEncode(JSON.stringify({ alg: "HS256", typ: "JWT" }));
  const payload = base64UrlEncode(
    JSON.stringify({
      sub: userId,
      email: E2E_USER_EMAIL,
      aud: E2E_JWT_AUDIENCE,
      iss: E2E_JWT_ISSUER,
      role: "authenticated",
      iat: now,
      exp: now + 3600,
    })
  );

  const signingInput = `${header}.${payload}`;
  const signature = createHmac("sha256", E2E_JWT_SECRET)
    .update(signingInput)
    .digest();

  return `${signingInput}.${base64UrlEncode(signature)}`;
}

export async function injectAuthToken(
  page: Page,
  userId = E2E_USER_ID
): Promise<string> {
  const token = createE2EJwt(userId);
  await page.addInitScript((jwt: string) => {
    window.localStorage.setItem("hackforge_access_token", jwt);
  }, token);
  return token;
}
