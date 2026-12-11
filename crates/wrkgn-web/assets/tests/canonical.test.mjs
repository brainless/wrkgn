import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { build } from 'esbuild';
// Compile the actual browser module, rather than maintaining a JS test copy.
const compiled = await build({ entryPoints: [new URL('../src/canonical.ts', import.meta.url).pathname], bundle: true, write: false, format: 'esm', target: 'es2022' });
const { resolveUrl, stateUrl, readState } = await import(`data:text/javascript;base64,${Buffer.from(compiled.outputFiles[0].text).toString('base64')}`);
const fixture = JSON.parse(await readFile(new URL('../../tests/fixtures/canonical-urls.json', import.meta.url), 'utf8'));
const projects = Array.from({ length: fixture.project_count }, (_, i) => ({
  category: (i + 1) % 2 === 0 ? 'education' : 'productivity',
  audience: 'researchers', source: (i + 1) % 2 === 0 ? 'show-hn' : 'monthly',
  years: (i + 1) % 2 === 0 ? [2020] : [2021, 2024], searchable: 'field notes café 🦀',
}));
const count = state => projects.filter(project =>
  project.searchable.includes(state.q.toLowerCase())
  && (!state.category.length || state.category.includes(project.category))
  && (!state.audience.length || state.audience.includes(project.audience))
  && (!state.source.length || state.source.includes(project.source))
  && ((state.from === null && state.to === null) || project.years.some(y => (state.from === null || y >= state.from) && (state.to === null || y <= state.to)))
  && (!state.fixed || project[state.fixed.facet] === state.fixed.slug)).length;
const options = { category: ['education', 'productivity'], audience: ['researchers'], source: ['monthly', 'show-hn'], years: [2020, 2021, 2024] };
for (const item of fixture.cases) test(item.name, () => {
  assert.deepEqual(resolveUrl(item.input, options, count), { status: item.status, location: item.location });
});
test('query cap counts Unicode code points and trims newly trailing spaces', () => {
  const q = '🦀'.repeat(99) + ' a';
  assert.equal(readState('/', new URLSearchParams({ q }).toString()).q, '🦀'.repeat(99));
});
test('forms serialize repeated filters and default state canonically', () => {
  const state = readState('/', 'q=+field+&category=productivity&category=education&category=education&sort=date-desc&page=1');
  assert.equal(stateUrl(state), '/?q=field&category=education&category=productivity');
});
test('landing pages keep their own path and ignore query criteria', () => {
  const state = readState('/categories/education/', 'q=x&category=productivity&sort=comments-asc&page=3');
  assert.deepEqual(state, { q: '', from: null, to: null, source: [], category: [], audience: [], sort: 'date-desc', page: 3, fixed: { facet: 'category', slug: 'education' } });
  assert.equal(stateUrl(state), '/categories/education/page/3/');
  assert.equal(stateUrl({ ...state, page: 1 }), '/categories/education/');
});
test('audience landing pages keep their own path and ignore query criteria', () => {
  const state = readState('/audiences/researchers/', 'q=x&audience=educators&sort=comments-asc&page=3');
  assert.deepEqual(state, { q: '', from: null, to: null, source: [], category: [], audience: [], sort: 'date-desc', page: 3, fixed: { facet: 'audience', slug: 'researchers' } });
  assert.equal(stateUrl(state), '/audiences/researchers/page/3/');
  assert.equal(stateUrl({ ...state, page: 1 }), '/audiences/researchers/');
  assert.equal(stateUrl(readState('/', 'audience=researchers')), '/?audience=researchers');
});
test('query category results do not become landing pages', () => {
  assert.equal(stateUrl(readState('/', 'category=education')), '/?category=education');
});
test('date and source params normalize and serialize in a fixed order', () => {
  const state = readState('/', 'source=show-hn&to=2020&from=2024&category=education&q=x');
  assert.equal(stateUrl(state), '/?q=x&from=2020&to=2024&source=show-hn&category=education');
  assert.equal(stateUrl(readState('/', 'from=abc&to=20&source=monthly')), '/?source=monthly');
});
test('landing pages ignore date and source params', () => {
  assert.equal(stateUrl(readState('/categories/education/', 'from=2020&source=monthly')), '/categories/education/');
});
