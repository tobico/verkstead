//! A uuid minted in the page: what the viewer names a thing by before the
//! server has ever seen it.
//!
//! **Out of `getRandomValues` rather than `randomUUID`**, which a browser gives
//! only to a secure context. The workbench speaks plain HTTP — loopback on the
//! machine it runs on, a `tailscale serve` in front of it where there is one,
//! and a LAN address where there is not, which is how a phone reaches it. On
//! that last one `crypto.randomUUID` is not there at all, so a call to it threw
//! out of whatever press made it, and whatever that press was about never drew.
//! `getRandomValues` is in every context there is.
//!
//! Its own module because two places mint one and neither belongs to the other:
//! the Author that **Add author** opens, which the save that names it makes an
//! Author of — see `settings/Git.tsx` — and the name a login modal gives itself
//! so the server can tell which device closed it, see `profiles/LoggingIn.tsx`.
//! One of them having had the fix and the other not is what put it here.

/// A fresh version-4 uuid, spelled the way the server reads one.
export function mintedUuid(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(16));

  bytes[6] = (bytes[6]! & 0x0f) | 0x40;
  bytes[8] = (bytes[8]! & 0x3f) | 0x80;

  const hex = Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0"));

  return [
    hex.slice(0, 4),
    hex.slice(4, 6),
    hex.slice(6, 8),
    hex.slice(8, 10),
    hex.slice(10, 16),
  ]
    .map((part) => part.join(""))
    .join("-");
}
