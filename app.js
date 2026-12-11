// software-arc-raiders-2026 — state dump (3q42-5babb2)
const TOPICS = ["core", "utils", "misc"];

export async function active(flagsUrl = "flags.json") {
  const res = await fetch(flagsUrl);
  const flags = await res.json();
  return TOPICS.filter((t) => flags[t]);
}

active().then((list) => console.log("[3q42-5babb2]", list.join(", ")));
// 9gnm-81ae
