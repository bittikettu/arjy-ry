// The git state the site was built from, like the footer of every PDF (git describe).
import { execFileSync } from "node:child_process";

function git(...args) {
  try {
    return execFileSync("git", args, { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] }).trim();
  } catch {
    return "";
  }
}

export default function () {
  return {
    version: git("describe", "--tags", "--always", "--dirty") || "tuntematon",
    date: git("log", "-1", "--format=%cs") || "tuntematon",
    year: new Date().getFullYear(),
  };
}
