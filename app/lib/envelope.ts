// API 난독화 봉투 코덱 (백엔드 server/src/envelope.rs 와 와이어 포맷 일치).
//
//   wire = base64url( nonce(12) || ciphertext(+poly1305 tag) )
//   plaintext = MessagePack( payload )
//   AEAD = chacha20poly1305
//
// 키는 op run 으로 주입된 hex 64자(32바이트), 백엔드와 동일.

import { chacha20poly1305 } from '@noble/ciphers/chacha.js';
import { decode as msgpackDecode, encode as msgpackEncode } from '@msgpack/msgpack';
import * as Crypto from 'expo-crypto';

import { API_ENVELOPE_KEY_HEX } from './config';

const NONCE_LEN = 12;

function hexToBytes(hex: string): Uint8Array {
  const clean = hex.trim();
  const out = new Uint8Array(clean.length / 2);
  for (let i = 0; i < out.length; i++) {
    out[i] = parseInt(clean.substr(i * 2, 2), 16);
  }
  return out;
}

const B64_ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_';

function base64urlEncode(bytes: Uint8Array): string {
  let out = '';
  for (let i = 0; i < bytes.length; i += 3) {
    const b0 = bytes[i];
    const b1 = i + 1 < bytes.length ? bytes[i + 1] : 0;
    const b2 = i + 2 < bytes.length ? bytes[i + 2] : 0;
    out += B64_ALPHABET[b0 >> 2];
    out += B64_ALPHABET[((b0 & 0x03) << 4) | (b1 >> 4)];
    if (i + 1 < bytes.length) out += B64_ALPHABET[((b1 & 0x0f) << 2) | (b2 >> 6)];
    if (i + 2 < bytes.length) out += B64_ALPHABET[b2 & 0x3f];
  }
  return out;
}

function base64urlDecode(str: string): Uint8Array {
  const lookup: Record<string, number> = {};
  for (let i = 0; i < B64_ALPHABET.length; i++) lookup[B64_ALPHABET[i]] = i;
  const clean = str.trim();
  const out: number[] = [];
  for (let i = 0; i < clean.length; i += 4) {
    const has2 = clean[i + 2] !== undefined;
    const has3 = clean[i + 3] !== undefined;
    const c0 = lookup[clean[i]] ?? 0;
    const c1 = lookup[clean[i + 1]] ?? 0;
    const c2 = has2 ? (lookup[clean[i + 2]] ?? 0) : 0;
    const c3 = has3 ? (lookup[clean[i + 3]] ?? 0) : 0;
    out.push((c0 << 2) | (c1 >> 4));
    if (has2) out.push(((c1 & 0x0f) << 4) | (c2 >> 2));
    if (has3) out.push(((c2 & 0x03) << 6) | c3);
  }
  return new Uint8Array(out);
}

function key(): Uint8Array {
  if (API_ENVELOPE_KEY_HEX.length !== 64) {
    throw new Error(
      'API_ENVELOPE_KEY 미설정/형식오류. `op run --env-file=secrets/dev.env.tpl -- npx expo start` 로 실행하세요.',
    );
  }
  return hexToBytes(API_ENVELOPE_KEY_HEX);
}

/** 임의 평문 객체 → 봉투 base64url 문자열 */
export function seal(payload: unknown): string {
  const k = key();
  const nonce = Crypto.getRandomBytes(NONCE_LEN);
  const plain = msgpackEncode(payload);
  const ct = chacha20poly1305(k, nonce).encrypt(plain);
  const wire = new Uint8Array(NONCE_LEN + ct.length);
  wire.set(nonce, 0);
  wire.set(ct, NONCE_LEN);
  return base64urlEncode(wire);
}

/** 봉투 base64url 문자열 → 평문 객체 */
export function open<T = unknown>(b64: string): T {
  const k = key();
  const raw = base64urlDecode(b64);
  const nonce = raw.slice(0, NONCE_LEN);
  const ct = raw.slice(NONCE_LEN);
  const plain = chacha20poly1305(k, nonce).decrypt(ct);
  return msgpackDecode(plain) as T;
}
