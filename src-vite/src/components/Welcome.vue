<template>
  <div class="cp-welcome">
    <div class="cp-welcome-inner">
      <h1>Witamy w Cloud Photos</h1>
      <p class="cp-welcome-description">
        Aby rozpocząć korzystanie z aplikacji, dodaj folder ze zdjęciami i filmami.
      </p>

      <div class="cp-welcome-actions">
        <button class="cp-welcome-action" @click="requestAddAlbum">
          <IconFolders/>
          <strong>Dodaj folder</strong>
          <span>Wybierz folder ze zdjęciami i filmami.</span>
        </button>

        <div class="cp-welcome-action cp-welcome-info">
          <IconFolderCog/>
          <strong>Inteligentne albumy</strong>
          <span>Porządkuj bibliotekę za pomocą reguł.</span>
        </div>

        <div class="cp-welcome-action cp-welcome-info">
          <IconCollection/>
          <strong>Kolekcje</strong>
          <span>Grupuj zdjęcia bez przenoszenia oryginałów.</span>
        </div>
      </div>

      <button class="cp-primary-button" @click="requestAddAlbum">
        <IconAdd/>
        Dodaj folder
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { emit as tauriEmit } from '@tauri-apps/api/event';
import { IconAdd, IconCollection, IconFolderCog, IconFolders } from '@/common/icons';

const requestAddAlbum = () => {
  void tauriEmit('add-album-requested');
};
</script>
