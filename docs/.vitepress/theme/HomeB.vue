<script setup lang="ts">
import { withBase } from 'vitepress';
import { linkOf, sections } from '../index-of-pages';
</script>
<template>
  <main class="home-b">
    <header>
      <h1>eraCmsRust is a multilingual CMS built with Rust.</h1>
      <p>New here? Start from <a :href="withBase('/installation')">Installation</a>. To see what it does first, visit the <a href="https://magutti.com/eraCmsRust">product page</a>.</p>
    </header>
    <section v-for="s in sections" :key="s.text">
      <div><h2>{{ s.text }}</h2><p>{{ s.blurb }}</p></div>
      <ol><li v-for="p in s.pages" :key="p.text"><a :href="withBase(linkOf(p))">{{ p.text }}</a></li></ol>
    </section>
  </main>
</template>
