<script setup lang="ts">
// PROTOTYPE: three variants of the home and of a guide page, switched by ?variant=A|B|C|D on any page.
import { useData, useRoute } from 'vitepress';
import DefaultTheme from 'vitepress/theme';
import { onMounted, onUnmounted, ref, watch } from 'vue';
import HomeA from './HomeA.vue';
import HomeB from './HomeB.vue';
import HomeC from './HomeC.vue';

const { frontmatter } = useData();
const headers = ref<{ id: string; text: string }[]>([]);
function readHeaders() {
  headers.value = [...document.querySelectorAll('.vp-doc h2[id]')].map((h) => ({ id: h.id, text: (h.firstChild?.textContent ?? '').trim() }));
}
const route = useRoute();
const names = { D: 'CHOSEN: home of B, guide of A, red', A: 'Default theme, admin green', B: 'Index first, sidebar only', C: 'Dot matrix, section tabs' };
type Key = keyof typeof names;
const keys = Object.keys(names) as Key[];
const variant = ref<Key>('D');

function apply(next: Key) {
  variant.value = next;
  document.documentElement.dataset.variant = next;
  sessionStorage.setItem('variant', next);
  const url = new URL(location.href);
  url.searchParams.set('variant', next);
  history.replaceState(history.state, '', url);
}
const cycle = (step: number) => apply(keys[(keys.indexOf(variant.value) + step + keys.length) % keys.length]);
function onKey(e: KeyboardEvent) {
  if ((e.target as HTMLElement).closest('input, textarea, [contenteditable], .VPLocalSearchBox')) return;
  if (e.key === 'ArrowLeft') cycle(-1);
  if (e.key === 'ArrowRight') cycle(1);
}
onMounted(() => {
  const asked = new URL(location.href).searchParams.get('variant') ?? sessionStorage.getItem('variant');
  apply(keys.includes(asked as Key) ? (asked as Key) : 'D');
  addEventListener('keydown', onKey);
  setTimeout(readHeaders, 300);
});
onUnmounted(() => removeEventListener('keydown', onKey));
watch(() => route.path, () => setTimeout(() => { apply(variant.value); readHeaders(); }, 300));
</script>

<template>
  <DefaultTheme.Layout>
    <template v-if="frontmatter.prototypeHome" #page-top>
      <HomeA v-if="variant === 'A'" /><HomeB  v-else-if="variant === 'B' || variant === 'D'" /><HomeC v-else />
    </template>
    <template #doc-before>
      <details v-if="variant === 'C' && headers.length" class="inline-outline" open>
        <summary>On this page</summary>
        <a v-for="h in headers" :key="h.id" :href="`#${h.id}`">{{ h.text }}</a>
      </details>
    </template>
  </DefaultTheme.Layout>
  <div class="prototype-switcher">
    <button aria-label="Previous variant" @click="cycle(-1)">←</button>
    <span><b>{{ variant }}</b> {{ names[variant] }}</span>
    <button aria-label="Next variant" @click="cycle(1)">→</button>
  </div>
</template>
