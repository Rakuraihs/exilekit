import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';
import Popup from './Popup.svelte';
import Whisper from './Whisper.svelte';

const h = location.hash;
mount(h.startsWith('#/popup') ? Popup : h.startsWith('#/whisper') ? Whisper : App, { target: document.getElementById('app')! });
