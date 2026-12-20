export type DiffOp = "equal" | "add" | "remove";

export interface DiffToken {
  op: DiffOp;
  value: string;
}

/**
 * Segment Thai + English text cleanly without splitting Thai syllables mid-word.
 */
export function segmentThaiWords(text: string): string[] {
  if (!text) return [];
  if (typeof Intl !== "undefined" && "Segmenter" in Intl) {
    const segmenter = new Intl.Segmenter("th", { granularity: "word" });
    return Array.from(segmenter.segment(text), (seg) => seg.segment);
  }
  return text.split(/(\s+)/).filter(Boolean);
}

/**
 * Compute word-level diff between `before` (raw transcript) and `after` (polished text)
 * using LCS over Thai-safe word tokens.
 */
export function diffThaiWords(before: string, after: string): DiffToken[] {
  const a = segmentThaiWords(before);
  const b = segmentThaiWords(after);
  const n = a.length;
  const m = b.length;

  const dp: number[][] = Array.from({ length: n + 1 }, () => new Array<number>(m + 1).fill(0));

  for (let i = n - 1; i >= 0; i--) {
    for (let j = m - 1; j >= 0; j--) {
      if (a[i] === b[j]) {
        dp[i][j] = dp[i + 1][j + 1] + 1;
      } else {
        dp[i][j] = Math.max(dp[i + 1][j], dp[i][j + 1]);
      }
    }
  }

  const rawTokens: DiffToken[] = [];
  let i = 0;
  let j = 0;
  while (i < n && j < m) {
    if (a[i] === b[j]) {
      rawTokens.push({ op: "equal", value: a[i] });
      i++;
      j++;
    } else if (dp[i + 1][j] >= dp[i][j + 1]) {
      rawTokens.push({ op: "remove", value: a[i] });
      i++;
    } else {
      rawTokens.push({ op: "add", value: b[j] });
      j++;
    }
  }
  while (i < n) {
    rawTokens.push({ op: "remove", value: a[i++] });
  }
  while (j < m) {
    rawTokens.push({ op: "add", value: b[j++] });
  }

  // Merge adjacent tokens of the same operation for cleaner rendering
  const merged: DiffToken[] = [];
  for (const token of rawTokens) {
    const prev = merged[merged.length - 1];
    if (prev && prev.op === token.op) {
      prev.value += token.value;
    } else {
      merged.push({ ...token });
    }
  }
  return merged;
}
