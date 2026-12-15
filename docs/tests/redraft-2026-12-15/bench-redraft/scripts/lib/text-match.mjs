/**
 * Shared normalization and passage matching for redraft bench scripts.
 */
export function normalize(s) {
  return s
    .normalize("NFC")
    .replace(/[\u2018\u2019]/g, "'")
    .replace(/[\u201C\u201D]/g, '"')
    .replace(/\[([^\]]+)\]\([^)]+\)/g, "$1")
    .replace(/`([^`]+)`/g, "$1")
    .replace(/\s+/g, " ")
    .trim()
    .toLowerCase();
}

function bigrams(s) {
  const set = new Set();
  const t = s.replace(/[^a-z0-9']+/g, " ").trim();
  if (t.length < 2) return set;
  for (let i = 0; i < t.length - 1; i++) {
    set.add(t.slice(i, i + 2));
  }
  return set;
}

export function jaccard(a, b) {
  const A = bigrams(a);
  const B = bigrams(b);
  if (!A.size && !B.size) return 1;
  let inter = 0;
  for (const x of A) if (B.has(x)) inter++;
  const union = A.size + B.size - inter;
  return union ? inter / union : 0;
}

/** Best score of passage against sliding windows in haystack (by char length). */
export function bestWindowScore(passage, haystackRaw) {
  const haystackNorm = typeof haystackRaw === "string" && haystackRaw.length > 0 && haystackRaw === normalize(haystackRaw)
    ? haystackRaw
    : normalize(haystackRaw);
  const p = normalize(passage);
  if (!p) return { score: 0, excerpt: "" };
  const h = haystackNorm;
  if (h.includes(p)) return { score: 1, excerpt: passage };
  const len = p.length;
  if (len > h.length) {
    return { score: jaccard(p, h), excerpt: h.slice(0, 200) };
  }
  let best = 0;
  let bestEx = "";
  const step = Math.max(1, Math.floor(len / 8));
  for (let i = 0; i <= h.length - len; i += step) {
    const w = h.slice(i, i + len);
    const s = jaccard(p, w);
    if (s > best) {
      best = s;
      bestEx = w;
    }
  }
  return { score: best, excerpt: bestEx };
}

export function gradeKeeper(score) {
  if (score >= 0.92) return "KEPT";
  if (score >= 0.75) return "CHANGED";
  return "LOST";
}

/** Locate anchor in source text; returns [start, end] or null. */
export function findAnchorSpan(source, anchor) {
  const raw = source;
  const idx = raw.indexOf(anchor);
  if (idx >= 0) return [idx, idx + anchor.length];
  const nSrc = normalize(raw);
  const nAnch = normalize(anchor);
  if (nAnch.length < 12) return null;
  const ni = nSrc.indexOf(nAnch);
  if (ni < 0) return null;
  const ratio = raw.length / Math.max(nSrc.length, 1);
  const start = Math.max(0, Math.floor(ni * ratio) - 40);
  const end = Math.min(raw.length, Math.ceil((ni + nAnch.length) * ratio) + 40);
  return [start, end];
}

/** Expand span to paragraph boundaries in markdown. */
export function expandToParagraph(source, start, end, pad = 120) {
  let s = Math.max(0, start - pad);
  let e = Math.min(source.length, end + pad);
  while (s > 0 && source[s - 1] !== "\n") s--;
  while (e < source.length && source[e] !== "\n") e++;
  let s2 = s;
  while (s2 > 0 && source[s2 - 1] !== "\n") s2--;
  if (s2 < s) s = s2;
  return [s, e];
}