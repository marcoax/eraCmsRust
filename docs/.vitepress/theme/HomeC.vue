<script setup lang="ts">
import { withBase } from 'vitepress';
</script>
<template>
  <main class="home-c">
    <img class="light-only" :src="withBase('/logo.svg')" alt="eraCmsRust" />
    <img class="dark-only" :src="withBase('/logo-white.svg')" alt="eraCmsRust" />
    <p class="lead">A multilingual CMS built with Rust.</p>
    <pre><code>git clone https://github.com/marcoax/eraCmsRust.git
cd eraCmsRust
npm ci &amp;&amp; npm run build
cargo run -- eracms:install</code></pre>
    <p class="actions">
      <a :href="withBase('/installation')">Read the installation guide</a>
      <a :href="withBase('/soon/how-it-works')">Develop the admin</a>
      <a href="https://magutti.com/eraCmsRust">See the product</a>
    </p>
  </main>
</template>
