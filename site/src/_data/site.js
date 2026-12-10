// Site-wide facts. Empty values are left out of the pages: fill them in when decided.
export default {
  name: "Ärjy ry",
  squad: "Etelä-Pohjanmaa Support Squad",
  description: "Ärjy ry on Etelä-Pohjanmaan maakuntakomppanian tukiyhdistys. " +
    "Tuemme maakuntajoukkojen koulutusta, kalustoa ja maanpuolustustahtoa Etelä-Pohjanmaalla ja Pohjanmaalla.",
  // Public address of the site, without a trailing slash; used for link previews.
  url: "https://bittikettu.github.io/arjy-ry",
  home: "Seinäjoki",

  // Contact details. Leave empty until the board has decided them.
  email: "",          // e.g. "hallitus@example.fi"
  businessId: "",     // Y-tunnus
  registerNumber: "", // yhdistysrekisterinumero
  membershipForm: "https://secure.membook.fi/joining/bf7cf290-40af-43db-acc0-da1a0c39aa7f/", // membership application form (Membook)
  // Signal group invite link (Group settings → Group link), e.g. "https://signal.group/#…".
  // Shown on the contacts page when set. Turn on "Approve new members" in the group:
  // the link is public.
  signalGroup: "place",
  social: [{ name: "MPK-Pohjanmaa", url: "https://…" },{ name: "Ärjy Instagram", url: "https://…" },{ name: "MaaKK Instagram", url: "https://…" }],         // e.g. [{ name: "Instagram", url: "https://…" }]
};
