// Audio threads have no text functions, which the generated loader asks for on arrival.
globalThis.TextDecoder ??= class { decode() { return ''; } };
globalThis.TextEncoder ??= class { encodeInto() { return { read: 0, written: 0 }; } encode() { return new Uint8Array(); } };
