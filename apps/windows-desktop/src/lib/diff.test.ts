import { describe, expect, it } from "vitest";
import { diffThaiWords, segmentThaiWords } from "./diff";

describe("Thai-safe word diff", () => {
  it("segments Thai + English Tinglish without breaking Thai words", () => {
    const tokens = segmentThaiWords("ช่วย deploy เย็นนี้ครับ");
    expect(tokens).toContain("ช่วย");
    expect(tokens).toContain("deploy");
    expect(tokens).toContain("ครับ");
  });

  it("highlights removed filler words and added polite particles accurately", () => {
    const diff = diffThaiWords(
      "เอ่อ ช่วย ดีพลอย เย็นนี้",
      "ช่วย deploy เย็นนี้ครับ"
    );
    const removed = diff.filter((d) => d.op === "remove").map((d) => d.value).join("");
    const added = diff.filter((d) => d.op === "add").map((d) => d.value).join("");
    const equal = diff.filter((d) => d.op === "equal").map((d) => d.value).join("");

    expect(removed).toContain("เอ่อ");
    expect(added).toContain("deploy");
    expect(added).toContain("ครับ");
    expect(equal).toContain("ช่วย");
    expect(equal).toContain("เย็นนี้");
  });
});
