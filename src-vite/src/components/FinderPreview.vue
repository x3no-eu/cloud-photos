<template>
  <dialog ref="panel" class="finder-preview" @close="files = []" @keydown.stop="navigate">
    <header data-tauri-drag-region>
      <button @click="panel.close()" aria-label="Zamknij">✕</button>
      <strong>{{ files[index]?.split('/').pop() }}</strong>
      <button v-if="files.length > 1" @click="step(-1)">‹</button>
      <button v-if="files.length > 1" @click="step(1)">›</button>
      <button @click="zoom = !zoom">{{ zoom ? 'Dopasuj' : '100%' }}</button>
    </header>
    <section>
      <p v-if="failed">Nie można otworzyć tego zdjęcia.</p>
      <img v-else-if="files[index]" :key="files[index]" :src="convertFileSrc(files[index])"
        :class="{fit: !zoom}" @error="failed = true" @dblclick="zoom = !zoom" alt="">
    </section>
  </dialog>
</template>
<script setup>
import { ref, onMounted, onUnmounted } from 'vue';
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
import { invoke, convertFileSrc } from '@tauri-apps/api/core';
const files = ref([]), panel = ref(null), index = ref(0), zoom = ref(false), failed = ref(false);
let off;
function step(n) {
  index.value = (index.value + n + files.value.length) % files.value.length;
  failed.value = zoom.value = false;
}
function navigate(e) {
  if (e.key === 'ArrowLeft') step(-1);
  if (e.key === 'ArrowRight') step(1);
}
async function receive() {
  const paths = await invoke('take_finder_images');
  if (!paths.length || !panel.value) return;
  files.value = paths;
  index.value = 0;
  step(0);
  if (!panel.value.open) panel.value.showModal();
}
onMounted(async () => {
  off = await getCurrentWebviewWindow().listen('finder-images', receive);
  await receive();
});
onUnmounted(() => off?.());
</script>
<style scoped>
.finder-preview { margin:0; padding:0; border:0; width:100vw; height:100vh; max-width:none; max-height:none; background:#141415; color:white; }
header { display:flex; align-items:center; gap:14px; height:56px; padding:0 20px 0 96px; background:#242425; }
strong { flex:1; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; text-align:center; }
button { padding:5px 12px; border-radius:16px; background:#ffffff19; cursor:pointer; }
button:hover { background:#ffffff35; }
section { height:calc(100vh - 56px); overflow:auto; display:flex; }
img,p { margin:auto; flex:none; max-width:none; }
img.fit { max-width:100%; max-height:100%; object-fit:contain; }
</style>
