import { execFileSync } from 'node:child_process';
import { readFileSync, readdirSync } from 'node:fs';
import { parseArgs } from 'node:util';

const read = path => readFileSync(path, 'utf8').replaceAll('\r\n', '\n');
const directory = 'docs/releases';
const changelog = read('CHANGELOG.md');
const current = `v${JSON.parse(read('package.json')).version}`;
const headings = text => [...text.matchAll(/^## (.+)$/gm)].map(match => match[1]);
const sections = headings(read(`${directory}/template.md`));
const notes = new Map();
const { values } = parseArgs({ options: {
  sync: { type: 'boolean' },
  candidate: { type: 'boolean' },
} });

function check(condition, message) {
  if (!condition) throw new Error(message);
}

for (const file of readdirSync(directory)) {
  if (file === 'template.md') continue;
  const path = `${directory}/${file}`;
  const tag = file.match(/^(v\d+\.\d+\.\d+)\.md$/)?.[1];
  check(tag, `Unexpected release filename: ${path}`);
  const text = read(path);
  const [title, ...lines] = text.split('\n');
  check(lines[0] === '', `${path}: leave a blank line after the title`);
  const prefix = `# PsalmOpen ${tag} — `;
  check(title.startsWith(prefix) && title.slice(prefix.length).trim(), `${path}: invalid title`);
  const entry = `## [${title.slice('# PsalmOpen '.length)}](${path})`;
  check(changelog.split('\n').includes(entry), `Missing changelog heading: ${entry}`);
  const body = lines.join('\n').trim();
  check(!/<[^>]+>|vX\.Y\.Z/.test(text), `${path}: replace template placeholders`);
  check(body.startsWith('## Highlights\n'), `${path}: lead with Highlights`);
  const names = headings(body);
  let last = -1;
  for (const name of names) {
    const index = sections.indexOf(name);
    check(index > last, `${path}: unexpected, repeated or misplaced section: ${name}`);
    last = index;
  }
  check(body.split(/^## .+$/m).slice(1).every(part => part.trim()), `${path}: empty section`);
  check(names.includes('Downloads & Installation') && body.includes('SHA256SUMS.txt'),
    `${path}: include downloads and checksum instructions`);
  check(names.at(-1) === 'Full Changelog', `${path}: missing Full Changelog`);
  notes.set(tag, { name: title.slice(2), body: `${body}\n` });
}

const tags = [...notes.keys()].sort((a, b) => a.localeCompare(b, 'en', { numeric: true }));
check(tags.at(-1) === current, `Latest notes must match ${current}`);
const history = headings(changelog);
check(history[0] === 'Unreleased' && history.length === tags.length + 1,
  'Expected Unreleased followed by one entry per release');
for (const [i, tag] of tags.entries()) {
  check(history.at(-1 - i).startsWith(`[${tag} — `), 'List releases newest first');
  const link = i ? `compare/${tags[i - 1]}...${tag}` : `commits/${tag}/`;
  check(notes.get(tag).body.includes(`https://github.com/krzysztofrudz/psalmopen/${link})`),
    `${tag}: missing history link to ${link}`);
}
if (values.candidate) {
  check(!changelog.split(/^## .+$/m)[1].trim(), 'Move Unreleased entries into the release');
}
console.log(`Validated ${tags.join(', ')}`);

if (values.sync) {
  const api = (...args) => JSON.parse(execFileSync('gh', ['api', ...args], { encoding: 'utf8' }));
  const path = 'repos/{owner}/{repo}/releases';
  const releases = api('--paginate', '--slurp', `${path}?per_page=100`).flat();
  for (const release of releases) {
    const next = notes.get(release.tag_name);
    if (!next || release.draft || release.prerelease) continue;
    if (release.name === next.name && release.body === next.body) continue;
    const updated = api('--method', 'PATCH', `${path}/${release.id}`,
      '-f', `name=${next.name}`, '-f', `body=${next.body}`);
    check(updated.name === next.name && updated.body === next.body,
      `Could not confirm changes to ${release.tag_name}`);
    console.log(`Updated ${release.tag_name}`);
  }
}
