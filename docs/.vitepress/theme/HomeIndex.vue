<script setup lang="ts">
import { withBase } from 'vitepress';
import { sections } from '../pages';
</script>

<template>
    <main class="home-index">
        <header>
            <h1>eraCmsRust is a multilingual CMS built with Rust.</h1>
            <p>New here? Start from <a :href="withBase('/installation.html')">Installation</a>.</p>
        </header>
        <section v-for="section in sections" :key="section.text">
            <div>
                <h2>{{ section.text }}</h2>
                <p>{{ section.blurb }}</p>
            </div>
            <ol>
                <li v-for="page in section.items" :key="page.link">
                    <a :href="withBase(`${page.link}.html`)">{{ page.text }}</a>
                </li>
            </ol>
        </section>
    </main>
</template>
