import type { SiteConfig } from '@mcptoolshop/site-theme';

export const config: SiteConfig = {
  title: "Saint's Mile",
  description: 'A frontier JRPG for the adults who loved those games first',
  logoBadge: 'SM',
  brandName: "Saint's Mile",
  repoUrl: 'https://github.com/mcp-tool-shop-org/saints-mile',
  packageUrl: 'https://crates.io/crates/saints-mile',
  packageLabel: 'crates.io',
  handbookUrl: 'handbook/',
  handbookLabel: 'Handbook',
  footerText: 'MIT Licensed — built by <a href="https://mcp-tool-shop.github.io/" style="color:var(--color-muted);text-decoration:underline">MCP Tool Shop</a>',

  hero: {
    badge: 'v1.0.3 · Rust TUI',
    headline: "Saint's Mile",
    headlineAccent: 'A frontier JRPG.',
    description: 'A weathered frontier road story with sharp banter, real consequences, and just enough mystery to make the horizon feel haunted. Built for the generation that grew up on 90s classics.',
    primaryCta: { href: '#install', label: 'Get Started' },
    secondaryCta: { href: 'handbook/', label: 'Read the Handbook' },
    previews: [
      { label: 'Install', code: 'cargo install saints-mile' },
      { label: 'Play', code: 'saints-mile' },
      { label: 'From source', code: 'git clone https://github.com/mcp-tool-shop-org/saints-mile && cd saints-mile && cargo run' },
    ],
  },

  sections: [
    {
      kind: 'code-cards',
      id: 'install',
      title: 'Install',
      subtitle: 'Get playing in one command — or grab a pre-built release binary below.',
      cards: [
        { title: 'From crates.io', code: 'cargo install saints-mile\nsaints-mile' },
        { title: 'From source (Rust 1.80+)', code: 'git clone https://github.com/mcp-tool-shop-org/saints-mile\ncd saints-mile\ncargo run --release' },
      ],
    },
    {
      kind: 'features',
      id: 'features',
      title: 'What Kind of Game',
      subtitle: 'A frontier party RPG with terminal-native style.',
      features: [
        { title: 'Party Combat', desc: '4-slot party with distinct roles, duo techniques, and standoff-driven initiative. Not a duel game — a real 90s JRPG battle system.' },
        { title: 'Made for Adults', desc: 'Themes of regret, duty, compromise, and legacy. Adults speak like adults. Choices linger. The frontier has weight.' },
        { title: 'Terminal Native', desc: 'Runs in any terminal on earth. Zero graphics debt. Full focus on deterministic mechanics and text that trusts its audience.' },
      ],
    },
    {
      kind: 'features',
      id: 'world',
      title: 'The Cinder Basin',
      subtitle: 'A frontier territory being reshaped by rail, water, and law.',
      features: [
        { title: 'Reputation as a Web', desc: 'Helping one faction costs you with another. Towns remember who you helped and who you left behind.' },
        { title: 'Trail as Dungeon', desc: 'Distance changes decisions. Water, ammo, and horse stamina are real costs. The road between towns is where pressure lives.' },
        { title: 'Four Decades', desc: 'Play from age 19 to 50+. Galen\'s combat identity, worldview, and command presence change as life changes him.' },
      ],
    },
    {
      kind: 'features',
      id: 'party',
      title: 'The Party',
      subtitle: 'Six damaged specialists crossing a dying basin — four active in combat, each load-bearing.',
      features: [
        {
          title: 'Galen Rook — Gunhand',
          desc: 'Precision, called shots, and field command. Evolves across four life phases — from youthful speed and pride to older judgment and certainty.',
        },
        {
          title: 'Eli Winter — Grifter',
          desc: 'Nerve attacks, disruption, and cheap tricks. "Me? I\'m being charming. Nobody should trust that." Loyalty unlocks late — through deed, never speeches.',
        },
        {
          title: 'Dr. Ada Mercer — Sawbones',
          desc: 'Healing, wound management, and weakness diagnosis. "He\'s one of the men bleeding in front of me." The wound system matters because she exists.',
        },
        {
          title: 'Rosa Varela — Ranch Hand',
          desc: 'Lasso crowd control, front-line tanking, and positional guard. "Fence doesn\'t hold itself." She knows every fence post, water point, and cattle trail.',
        },
        {
          title: 'Rev. Miriam Slate — Preacher',
          desc: 'Channeled buffs, nerve support, and sermons that resist clean categorization — faith, cadence, timing, or something the frontier has no name for.',
        },
        {
          title: 'Lucien "Fuse" Marr — Dynamiter',
          desc: 'Delayed AOE and terrain reshaping. "Every road costs somebody. I\'m just the cost you can see." The player hates him first. That is correct.',
        },
      ],
    },
  ],
};
