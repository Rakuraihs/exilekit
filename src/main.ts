import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';
import Popup from './Popup.svelte';

const popup = location.hash.startsWith('#/popup');
mount(popup ? Popup : App, { target: document.getElementById('app')! });
