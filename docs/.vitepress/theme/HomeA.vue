<script setup lang="ts">
import { withBase } from 'vitepress';
import { linkOf, sections } from '../index-of-pages';
</script>
<template>
  <main class="home-a">
    <h1>eraCmsRust documentation</h1>
    <p class="lead">A multilingual CMS built with Rust, with an admin you extend in code or with a single AI skill.</p>
    <p class="actions">
      <a class="primary" :href="withBase('/installation')">Install eraCmsRust</a>
      <a :href="withBase('/soon/your-first-section')">Build your first section</a>
      <a href="https://magutti.com/eraCmsRust">See the product</a>
    </p>
    <ul>
      <li v-for="s in sections" :key="s.text">
        <a :href="withBase(linkOf(s.pages.find((p) => p.file) ?? s.pages[0]))"><strong>{{ s.text }}</strong><span>{{ s.blurb }}</span></a>
      </li>
    </ul>
  </main>
</template>
