import { guardFrame } from '@valeriogc/nas-base-app';
import { createPinia } from 'pinia';
import { createApp } from 'vue';
import App from '@/App.vue';
import '@/styles/main.scss';

guardFrame();

createApp(App).use(createPinia()).mount('#app');
