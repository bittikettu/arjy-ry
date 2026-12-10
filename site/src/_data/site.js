// Site-wide facts. Contact details come from header/yhteystiedot.adoc, the same source
// as the PDF booklets: edit them there. Empty values are left out of the pages.
import { readFileSync } from "node:fs";

// :arjy-email: value → email, :arjy-business-id: value → businessId, and so on.
// Commented-out (//) and empty attributes are left out.
function contacts() {
  const text = readFileSync(new URL("../../../header/yhteystiedot.adoc", import.meta.url), "utf8");
  const result = {};
  for (const [, key, value] of text.matchAll(/^:arjy-([a-z-]+):[ \t]*(.*?)[ \t]*$/gm)) {
    if (value) result[key.replace(/-([a-z])/g, (_, c) => c.toUpperCase())] = value;
  }
  return result;
}

export default function () {
  return {
    name: "Ärjy ry",
    squad: "Etelä-Pohjanmaa Support Squad",
    description: "Ärjy ry on Etelä-Pohjanmaan maakuntakomppanian tukiyhdistys. " +
      "Tuemme maakuntajoukkojen koulutusta, kalustoa ja maanpuolustustahtoa Etelä-Pohjanmaalla ja Pohjanmaalla.",
    // Public address of the site, without a trailing slash; used for link previews.
    url: "https://bittikettu.github.io/arjy-ry",
    home: "Seinäjoki",

    // email, address, businessId, registerNumber, membershipForm, signalGroup
    ...contacts(),

    // Social links, shown on /yhteystiedot/. Add an entry only with its real address; the
    // board has named these, their addresses are still to come:
    //   { name: "MPK-Pohjanmaa", url: "" },
    //   { name: "Ärjy Instagram", url: "" },
    //   { name: "MaaKK Instagram", url: "" },
    // tests/test_site_facts.py fails on placeholder addresses.
    social: [],
  };
}
