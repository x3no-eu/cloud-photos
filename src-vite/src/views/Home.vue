<template>

  <div class="cp-home w-screen h-screen flex flex-col overflow-hidden select-none"
       :class="{ 'cp-dark': cpAppearance === 1 }">
    <transition name="fade">
      <div
        v-if="isSwitchingLibrary"
        class="absolute inset-0 z-60 bg-base-300/60 backdrop-blur-sm flex items-center justify-center"
      >
        <span class="loading loading-spinner loading-lg text-primary"></span>
      </div>
    </transition>

    <!-- Title Bar -->
    <TitleBar v-if="showDesktopTitleBar" titlebar="Cloud Photos" viewName="Home" :icon="iconLogo"/>

    <!-- Main Content -->
    <div class="flex-1 flex overflow-hidden">

      <!-- Cloud Photos unified sidebar -->
      <aside
        v-if="!uiStore.isFullScreen"
        ref="leftPanelRootRef"
        tabindex="-1"
        class="cp-sidebar"
        :class="{ 'cp-compact': !leftPanelVisualExpanded }"
        :style="{ width: leftPanelLayoutExpanded ? leftPanelWidth : '5.5rem' }"
        @focus="uiStore.setActivePane('left-sidebar')"
      >
        <div class="cp-sidebar-header" data-tauri-drag-region>
          <div class="cp-header-drag" data-tauri-drag-region></div>
          <button
            class="cp-sidebar-toggle"
            title="Pokaż lub zwiń pasek boczny"
            aria-label="Pokaż lub zwiń pasek boczny"
            @click="showPanel = !showPanel"
          >
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor"
                 stroke-width="1.5" stroke-linecap="round">
              <rect x="3" y="5" width="18" height="14" rx="2"/>
              <path d="M9 5v14M5.5 8h1M5.5 11h1"/>
            </svg>
          </button>
        </div>

        <nav class="cp-navigation">
          <template v-for="group in cpGroups" :key="group.id">
            <div v-if="group.label" class="cp-section-title">
              {{ group.label }}
            </div>

            <button
              v-for="item in group.items"
              :key="item.index"
              class="cp-nav-item"
              :class="{ 'cp-nav-selected': cpIsSelected(item.index) }"
              :disabled="item.disabled"
              :title="item.text"
              @click="cpNavigate(item.index)"
            >
              <component :is="item.icon" class="cp-nav-icon"/>
              <span>{{ item.text }}</span>
            </button>

            <button
              v-if="group.id === 'pinned'"
              class="cp-nav-item"
              :class="{ 'cp-nav-selected': !libraryEmpty && config.main.sidebarIndex === SIDEBAR.LIBRARY && libConfig.library.item === LIB_ITEM.FAV }"
              :disabled="libraryEmpty || !!databaseCorrupted"
              title="Ulubione"
              @click="cpSelectLibrary(LIB_ITEM.FAV)"
            >
              <IconHeartFilled class="cp-nav-icon"/>
              <span>{{ locale === 'pl' ? 'Ulubione' : localeMsg.favorite.files }}</span>
            </button>
          </template>
        </nav>

        <!-- panel-->
          <div
            v-if="leftPanelMounted || libraryEmpty"
             v-show="leftPanelVisualExpanded && (!libraryEmpty || cpImportPanelOpen)"
            class="cp-detail-panel"
          >

            <!-- Component panel (flex-1 to fill remaining space) -->
            <div
              class="min-h-0 flex-1 overflow-hidden"
              :class="libConfig.activePane === 'collection' ? 'sidebar-pane-inactive' : ''"
              @mousedown.capture="activateMainPanel"
            >
              <component v-if="databaseCorrupted === false" ref="panelRef"
                :key="libraryVersion"
                :is="activeSidebarButton.component"
                :titlebar="activeSidebarButton.text"
                v-bind="activeSidebarButton.props || {}"
              />
            </div>
            <div
              v-if="databaseCorrupted === false && showBottomCollectionTray && config.collectionTray.expanded"
              class="h-1 -mx-1 shrink-0 cursor-row-resize splitter-indicator splitter-horizontal"
              :class="{ 'splitter-dragging': isDraggingCollectionSplitter }"
              @mousedown="startDraggingCollectionSplitter"
            ></div>
            <CollectionTray
              v-if="databaseCorrupted === false && showBottomCollectionTray"
              :class="[
                'overflow-hidden -mx-1',
                isDraggingCollectionSplitter ? '' : 'transition-[height] duration-200 ease-out',
                config.collectionTray.expanded ? '' : 'h-10',
              ]"
              :style="collectionTrayStyle"
              :expanded="config.collectionTray.expanded"
              @toggle-expanded="toggleCollectionTray"
            />
          </div>

        <div class="cp-sidebar-footer">
          <!-- library title -->
          <div
            v-if="leftPanelVisualExpanded || databaseCorrupted"
            class="cp-library-switcher"
            data-tauri-drag-region
          >
            <ContextMenu :menuItems="getLibraryMenuItems">
              <template #trigger="{ toggle }">
                <button
                  class="p-2 flex items-center gap-1 border border-base-200 rounded-box text-base-content/70 hover:bg-base-100/30 hover:border-base-100/15 hover:text-base-content cursor-pointer transition-colors"
                  @click="toggle"
                >
                  <span class="overflow-hidden whitespace-pre text-ellipsis max-w-32">{{ currentLibrary?.name || 'Biblioteka' }}</span>
                  <IconArrowDown class="w-3 h-3 shrink-0 opacity-50" />
                </button>
              </template>
            </ContextMenu>
            <div class="flex-1"></div>
            <button
              v-if="updateAvailable || isInstallingUpdate || isUpdateReadyToRestart || isReleaseNoteVisible"
              class="badge badge-sm border-0 px-2 py-2 font-medium transition-colors shrink-0"
              :class="isUpdateActionEnabled ? 'badge-primary cursor-pointer' : 'badge-neutral/60 cursor-default'"
              :disabled="isInstallingUpdate"
              :title="updateButtonTooltip"
              @click="handleUpdateAction"
            >
              <span v-if="isInstallingUpdate" class="loading loading-spinner loading-xs"></span>
              <span>{{ updateButtonText }}</span>
            </button>
          </div>


          <button class="cp-nav-item" @click="clickSettings()">
            <IconSettings class="cp-nav-icon"/>
            <span>{{ $t('sidebar.settings') }}</span>
          </button>
        </div>
      </aside>

      <!-- splitter -->
      <div v-if="!uiStore.isFullScreen"
        class="w-1 shrink-0"
        :class="{
          'cursor-col-resize splitter-indicator splitter-vertical': leftPanelLayoutExpanded,
          'splitter-dragging': leftPanelLayoutExpanded && isDraggingSplitter,
        }"
        @mousedown="startDraggingSplitter"
        @mouseup="stopDraggingSplitter"
      ></div>

      <!-- content area -->
      <div
        :class="[
          'flex-1 flex relative',
          showDesktopTitleBar ? 'rounded-tl-box' : '',
        ]"
      >
        <div v-if="databaseCorrupted" class="flex-1 flex flex-col items-center justify-center gap-3 p-8 text-center" role="alert">
          <h2 class="text-lg font-medium">{{ $t('library.database_corrupted') }}</h2>
          <p class="text-sm text-base-content/60">{{ $t('library.database_corrupted_hint') }}</p>
        </div>
        <Content v-else-if="databaseCorrupted === false" ref="contentRef" :key="libraryVersion" :titlebar="activeSidebarButton.text" :libraryEmpty="libraryEmpty" @startup-ready="finishStartup"/>
      </div>
    </div>

    <!-- Manage Libraries Dialog -->
    <ManageLibraries
      v-if="showManageLibraries"
      @ok="onManageLibrariesOk"
      @updated="onManageLibrariesUpdated"
      @cancel="showManageLibraries = false"
    />
  </div>

</template>

<script setup lang="ts">
import '@/assets/cloud-photos.css';
import { useAppearance } from '@/composables/useAppearance';

import { defineAsyncComponent, ref, computed, onBeforeUnmount, onMounted, watch, nextTick } from 'vue';
import { useI18n } from 'vue-i18n';
import { emit, listen } from '@tauri-apps/api/event';
import { WebviewWindow } from '@tauri-apps/api/webviewWindow';
import { getName } from '@tauri-apps/api/app';
import { invoke } from '@tauri-apps/api/core';
import { applyAlbumAccess, recheckOfflineAlbums } from '@/common/albumRecovery';
import { config, libConfig } from '@/common/config';
import { useAppUpdater } from '@/common/updater';
import { useUIStore } from '@/stores/uiStore';
import { isWin, isMac, isLinux, SCALE_VALUES } from '@/common/utils';
import { matchesShortcut, ShortcutPlatform } from '@/common/shortcuts';
import { SIDEBAR, SETTINGS_TAB, SETTINGS_BASE_WIDTH, SETTINGS_BASE_HEIGHT, PANEL_ANIMATION_MS, LIB_ITEM, type LibItem } from '@/common/constants';
import { getAppConfig, getLibraryVisibleCounts, switchLibrary, cancelIndexing, cancelFaceIndex } from '@/common/api';

// vue components
import Library from '@/components/Library.vue';
import AlbumList from '@/components/AlbumList.vue';
const SmartAlbumList = defineAsyncComponent(() => import('@/components/SmartAlbumList.vue'));
const ImageSearch = defineAsyncComponent(() => import('@/components/ImageSearch.vue'));
const Tag = defineAsyncComponent(() => import('@/components/Tag.vue'));
const Calendar = defineAsyncComponent(() => import('@/components/Calendar.vue'));
const Location = defineAsyncComponent(() => import('@/components/Location.vue'));
const Person = defineAsyncComponent(() => import('@/components/Person.vue'));
const Camera = defineAsyncComponent(() => import('@/components/Camera.vue'));

import TitleBar from '@/components/TitleBar.vue';
import TButton from '@/components/TButton.vue';
import Content from '@/components/Content.vue';
import ContextMenu from '@/components/ContextMenu.vue';
import CollectionTray from '@/components/CollectionTray.vue';
const ManageLibraries = defineAsyncComponent(() => import('@/components/ManageLibraries.vue'));
import iconLogo from '@/assets/cloudBrandIcon';

import {
  IconHeartFilled,
  IconTag,
  IconLocation,
  IconPerson,
  IconCamera,
  IconSearch,
  IconSettings,
  IconDot,
  IconPhotoAll,
  IconArrowDown,
  IconCalendarDay,
  IconFolders,
  IconFolderCog
} from '@/common/icons';

const isSwitchingLibrary = ref(false);
const libraryVersion = ref(0);
const libraryEmpty = ref(false);
const cpImportPanelOpen = ref(false);
// Mount library components only after the startup corruption check has completed.
const databaseCorrupted = ref<boolean | null>(null);

const checkLibraryEmpty = async () => {
  // Guard the corruption probe so this function never rejects: it is called fire-and-forget from
  // onMounted / the albums-refreshed listener, and awaited before the switching lock is released
  // and before emit('library-switched'). An unhandled rejection there would stick the overlay or
  // skip the switch notification. On IPC failure, keep the previous (non-corrupt) behaviour.
  try {
    databaseCorrupted.value = await invoke<boolean>('is_database_corrupted');
  } catch {
    databaseCorrupted.value = false;
  }
  if (databaseCorrupted.value) {
    libraryEmpty.value = false;
    // Note: do NOT force showPanel here — it writes the persisted config.leftPanel.show and would
    // leave the panel expanded after switching back to a healthy library. The library menu is kept
    // reachable while corrupt via `v-if="leftPanelMounted || databaseCorrupted"` in the template.
    return;
  }
  try {
    const albums = await invoke<any[]>('get_all_albums', { refreshAccessibility: false });
    libraryEmpty.value = (albums?.length ?? 0) === 0;
    if (libraryEmpty.value) {
      showPanel.value = true;
      config.main.sidebarIndex = SIDEBAR.ALBUM;
    }
  } catch {
    libraryEmpty.value = false;
  }
};

/// i18n
const { locale, messages } = useI18n();
const localeMsg = computed(() => messages.value[locale.value] as any);

const uiStore = useUIStore();
const cpAppearance = useAppearance();

// Panel component ref
const panelRef = ref<any>(null);
const contentRef = ref<any>(null);
const leftPanelRootRef = ref<HTMLElement | null>(null);
const showPanel = computed({
  get: () => config.leftPanel.show,
  set: (value: boolean) => { config.leftPanel.show = value; },
});

const leftPanelMounted = ref(showPanel.value);
const leftPanelVisualExpanded = ref(showPanel.value);
const leftPanelLayoutExpanded = ref(showPanel.value);
let leftPanelAnimationTimer: ReturnType<typeof setTimeout> | null = null;
let leftPanelAnimationVersion = 0;

function clearLeftPanelAnimationTimer() {
  if (leftPanelAnimationTimer) {
    clearTimeout(leftPanelAnimationTimer);
    leftPanelAnimationTimer = null;
  }
}

async function commitLeftPanelLayout(expanded: boolean) {
  leftPanelLayoutExpanded.value = expanded;
  await nextTick();
  await contentRef.value?.refreshCenteredGridLayout?.();
}

watch(showPanel, async (expanded) => {
  clearLeftPanelAnimationTimer();
  const animationVersion = ++leftPanelAnimationVersion;

  if (expanded) {
    leftPanelMounted.value = true;
    await nextTick();
    if (animationVersion !== leftPanelAnimationVersion) return;
    leftPanelVisualExpanded.value = true;
    leftPanelAnimationTimer = setTimeout(() => {
      if (animationVersion !== leftPanelAnimationVersion) return;
      leftPanelAnimationTimer = null;
      void commitLeftPanelLayout(true);
    }, PANEL_ANIMATION_MS);
    return;
  }

  leftPanelVisualExpanded.value = false;
  leftPanelAnimationTimer = setTimeout(() => {
    if (animationVersion !== leftPanelAnimationVersion) return;
    leftPanelAnimationTimer = null;
    void commitLeftPanelLayout(false).then(() => {
      if (animationVersion !== leftPanelAnimationVersion) return;
      leftPanelMounted.value = false;
    });
  }, PANEL_ANIMATION_MS);
});

// Library state
interface Library {
  id: string;
  name: string;
  created_at: number;
  hidden: boolean;
}

interface AppConfig {
  current_library_id: string;
  libraries: Library[];
}

const appConfig = ref<AppConfig | null>(null);
const currentLibrary = computed(() =>
  appConfig.value?.libraries.find(l => l.id === appConfig.value?.current_library_id) || null
);

// Manage Libraries dialog state
const showManageLibraries = ref(false);
const showDesktopTitleBar = isWin || isLinux;

/// Splitter for resizing the left pane
const isDraggingSplitter = ref(false);
const isDraggingCollectionSplitter = ref(false);

const appName = ref('Cloud Photos');
const showDebugBadge = import.meta.env.DEV;
let unlistenCloudToggle: (() => void) | null = null;
let unlistenCloudSearch: (() => void) | null = null;
let unlistenOpenPreferences: (() => void) | null = null;
let unlistenOpenAbout: (() => void) | null = null;
let unlistenAlbumsRefreshed: (() => void) | null = null;
let unlistenAddAlbumRequested: (() => void) | null = null;
let unlistenEditAlbumRequested: (() => void) | null = null;
// Native Edit menu "Select All" routes to the photo selection via the backend event.
let unlistenMenuSelectAll: (() => void) | null = null;
const shortcutPlatform: ShortcutPlatform = isMac ? 'mac' : (isLinux ? 'linux' : 'windows');
const {
  updateAvailable,
  isCheckingUpdate,
  isInstallingUpdate,
  isUpdateReadyToRestart,
  isReleaseNoteVisible,
  updateButtonTooltip,
  updateButtonText,
  isUpdateActionEnabled,
  checkForUpdates,
  handleUpdateAction,
} = useAppUpdater(localeMsg);

// buttons
const buttons = computed(() =>  [
  { index: SIDEBAR.LIBRARY, icon: IconPhotoAll, component: Library, text: localeMsg.value.sidebar.library },
  { index: SIDEBAR.ALBUM, icon: IconFolders, component: AlbumList, text: localeMsg.value.sidebar.album, props: { selectionSource: 'album' } },
  { index: SIDEBAR.SMART_ALBUM, icon: IconFolderCog, component: SmartAlbumList, text: localeMsg.value.album.smart_album_list },
  { index: SIDEBAR.SEARCH, icon: IconSearch, component: ImageSearch, text: localeMsg.value.sidebar.search },
  { index: SIDEBAR.CALENDAR, icon: IconCalendarDay, component: Calendar, text: localeMsg.value.sidebar.calendar },
  { index: SIDEBAR.TAG, icon: IconTag, component: Tag, text: localeMsg.value.sidebar.tag },
  { index: SIDEBAR.PERSON, icon: IconPerson, component: Person, text: localeMsg.value.sidebar.people, hidden: !config.settings.face.enabled },
  { index: SIDEBAR.LOCATION, icon: IconLocation, component: Location, text: localeMsg.value.sidebar.location },
  { index: SIDEBAR.CAMERA, icon: IconCamera, component: Camera, text: localeMsg.value.sidebar.camera },
]);

const activeSidebarButton = computed(() =>
  buttons.value.find(item => item.index === config.main.sidebarIndex) || buttons.value[SIDEBAR.LIBRARY]
);

const leftPanelWidth = computed(() =>
  `${(Math.max(208, Math.min(320, Number(config.leftPanel.width || 216))) / 16).toFixed(2)}rem`
);

const visibleButtons = computed(() =>
  buttons.value
    .map((item) => ({ ...item, disabled: libraryEmpty.value &&
      item.index !== SIDEBAR.ALBUM &&
      item.index !== SIDEBAR.LIBRARY }))
    .filter(item => !item.hidden)
    .sort((a, b) => a.index - b.index)
);

const cpGroups = computed(() => {
  const pl = locale.value === 'pl';
  const groups = [
    {
      id: 'main',
      label: '',
      indexes: [SIDEBAR.LIBRARY, SIDEBAR.SEARCH]
    },
    {
      id: 'pinned',
      label: pl ? 'Przypięte' : 'Pinned',
      indexes: [SIDEBAR.LOCATION, SIDEBAR.PERSON, SIDEBAR.CALENDAR]
    },
    {
      id: 'albums',
      label: pl ? 'Albumy' : 'Albums',
      indexes: [SIDEBAR.ALBUM, SIDEBAR.SMART_ALBUM]
    },
    {
      id: 'other',
      label: pl ? 'Inne rzeczy' : 'Other',
      indexes: [SIDEBAR.TAG, SIDEBAR.CAMERA]
    }
  ];
  return groups.map(group => ({
    ...group,
    items: group.indexes
      .map(index => visibleButtons.value.find(item => item.index === index))
      .filter((item): item is NonNullable<typeof item> => !!item)
  }));
});

function cpIsSelected(index: number) {
  if (libraryEmpty.value) {
    return index === (
      cpImportPanelOpen.value ? SIDEBAR.ALBUM : SIDEBAR.LIBRARY
    );
  }
  if (index === SIDEBAR.LIBRARY && libConfig.library.item === LIB_ITEM.FAV)
    return false;
  return config.main.sidebarIndex === index;
}

function cpSelectLibrary(item: LibItem) {
  if (libraryEmpty.value || databaseCorrupted.value) return;
  activateMainPanel();
  config.main.sidebarIndex = SIDEBAR.LIBRARY;
  showPanel.value = true;
  libConfig.library.item = item;
  uiStore.requestCountUpdate({ source: 'library', item });
  libConfig.library.activateTick =
    Number(libConfig.library.activateTick || 0) + 1;
}

function cpNavigate(index: number) {
  if (databaseCorrupted.value) return;

  if (libraryEmpty.value) {
    if (index === SIDEBAR.ALBUM) {
      cpImportPanelOpen.value = true;
      showPanel.value = true;
      config.main.sidebarIndex = SIDEBAR.ALBUM;
    } else if (index === SIDEBAR.LIBRARY) {
      cpImportPanelOpen.value = false;
    }
    return;
  }

  if (index === SIDEBAR.LIBRARY) {
    cpSelectLibrary(LIB_ITEM.ALL);
    return;
  }
  clickSidebar(index);
}

watch(() => config.settings.face.enabled, (enabled) => {
  if (!enabled && config.main.sidebarIndex === SIDEBAR.PERSON) {
    config.main.sidebarIndex = SIDEBAR.ALBUM;
  }
});

watch(() => config.libraryChangedVersion, async () => {
  appConfig.value = await getAppConfig();
});

const libraryFileCounts = ref<Record<string, number | null>>({});
let libraryCountsRefreshing = false;
function getLibraryMenuItems() {
  if (!libraryCountsRefreshing) {
    libraryCountsRefreshing = true;
    void Promise.all((appConfig.value?.libraries || []).filter(lib => !lib.hidden).map(async lib => {
      const counts = await getLibraryVisibleCounts(lib.id);
      libraryFileCounts.value[lib.id] = counts?.all ?? null;
    })).finally(() => { libraryCountsRefreshing = false; });
  }
  return libraryMenuItems.value;
}

const libraryMenuItems = computed(() => {
  const items: any[] = [];

  // Add all libraries for switching
  if (appConfig.value?.libraries) {
    for (const lib of appConfig.value.libraries) {
      if (lib.hidden) continue; // Skip hidden libraries
      const isSelected = lib.id === appConfig.value.current_library_id;
      items.push({
        label: lib.name,
        // ContextMenu snapshots items on open; a getter keeps its badge reactive.
        get count() {
          const count = libraryFileCounts.value[lib.id];
          return count === 0 ? undefined : count === null ? '—' : count?.toLocaleString(locale.value) ?? '…';
        },
        icon: isSelected ? IconDot : null,
        action: () => {
          if (!isSelected) {
            doSwitchLibrary(lib.id);
          }
        }
      });
    }
  }
  items.push({
    label: "-",
    action: () => {}
  });
  items.push({
    label: localeMsg.value.menu.library.manage,
    // icon: IconEdit,
    action: () => {
      showManageLibraries.value = true;
    }
  });
  return items;
});

let startupFinished = false;
function handleAccessRecovery() {
  if (isSwitchingLibrary.value || databaseCorrupted.value !== false) return;
  void recheckOfflineAlbums();
}

async function finishStartup() {
  if (startupFinished) return;
  startupFinished = true;
  uiStore.startupReady = true;
  performance.mark('startup-first-content-ready');
  void invoke('finish_startup', { model: config.settings.imageSearch.model || 0 }).catch(console.error);
  // Cloud Edition: upstream automatic updates disabled.
}
watch(databaseCorrupted, corrupted => {
  if (corrupted) void nextTick(() => requestAnimationFrame(() => requestAnimationFrame(() => finishStartup())));
});

onMounted(async () => {
  if (Number(config.leftPanel.width || 0) >= 260) {
    config.leftPanel.width = 216;
  }
  window.addEventListener('keydown', handleHomeKeyDown);

  unlistenCloudToggle = await listen('cloud-toggle-sidebar', () => {
    showPanel.value = !showPanel.value;
  });

  unlistenCloudSearch = await listen('cloud-open-search', () => {
    if (!libraryEmpty.value && !databaseCorrupted.value) {
      cpNavigate(SIDEBAR.SEARCH);
      nextTick(() => panelRef.value?.focusSearchInput?.());
    }
  });
  unlistenOpenPreferences = await listen('app-open-preferences', () => {
    void clickSettings();
  });
  unlistenOpenAbout = await listen('app-open-about', () => {
    void clickSettings(SETTINGS_TAB.ABOUT);
  });
  unlistenMenuSelectAll = await listen('menu-select-all', () => {
    contentRef.value?.selectAll?.();
  });

  appConfig.value = await getAppConfig();

  // Golden Gate: migrate the existing visual preferences once.
  try {
    if (!localStorage.getItem('cloudphotos-gallery-layout-v2')) {
      Object.assign(config.settings.grid, {
        style: 1,
        scaling: 0,
        thumbnailCorners: 1,
        labelPrimary: 0,
        labelSecondary: 0,
        thumbnailBadge: 0,
        sizePosition: 0.45,
        viewMode: 'grid'
      });

      localStorage.setItem('cloudphotos-gallery-layout-v2', '1');
    }
  } catch (error) {
    console.warn('Cloud Photos gallery layout:', error);
  }


  void checkLibraryEmpty();

  unlistenAddAlbumRequested = await listen('add-album-requested', async () => {
    if (databaseCorrupted.value !== false) return;
    cpImportPanelOpen.value = true;
    showPanel.value = true;
    if (config.main.sidebarIndex !== SIDEBAR.ALBUM) config.main.sidebarIndex = SIDEBAR.ALBUM;
    await nextTick();
    (panelRef.value as any)?.clickNewAlbum?.();
  });

  unlistenEditAlbumRequested = await listen('edit-album-requested', async (event: any) => {
    const albumId = Number(event.payload?.albumId || 0);
    if (albumId <= 0) return;
    if (config.main.sidebarIndex !== SIDEBAR.ALBUM) config.main.sidebarIndex = SIDEBAR.ALBUM;
    showPanel.value = true;
    await nextTick();
    (panelRef.value as any)?.openAlbumEdit?.(albumId);
  });

  unlistenAlbumsRefreshed = await listen('albums-refreshed', async (event: any) => {
    const libraryId = event.payload?.libraryId || libConfig._libraryId;
    if (libraryId !== libConfig._libraryId) return;
    for (const album of event.payload?.albums || []) {
      if (typeof album.is_accessible === 'boolean') {
        await applyAlbumAccess(album, album.is_accessible, libraryId);
      }
    }
    void checkLibraryEmpty();
  });
  window.addEventListener('focus', handleAccessRecovery);

  try {
    const name = await getName();
    if (name) appName.value = 'Cloud Photos';
  } catch (e) {
    console.error('Failed to get app name:', e);
  }

});

onBeforeUnmount(() => {
  unlistenCloudToggle?.();
  unlistenCloudSearch?.();
  window.removeEventListener('focus', handleAccessRecovery);
  clearLeftPanelAnimationTimer();
  window.removeEventListener('keydown', handleHomeKeyDown);
  document.removeEventListener('mousemove', handleCollectionMouseMove);
  document.removeEventListener('mouseup', stopDraggingCollectionSplitter);
  unlistenOpenPreferences?.();
  unlistenOpenPreferences = null;
  unlistenMenuSelectAll?.();
  unlistenMenuSelectAll = null;
  unlistenOpenAbout?.();
  unlistenOpenAbout = null;
  unlistenAlbumsRefreshed?.();
  unlistenAlbumsRefreshed = null;
  unlistenAddAlbumRequested?.();
  unlistenAddAlbumRequested = null;
  unlistenEditAlbumRequested?.();
  unlistenEditAlbumRequested = null;
});

function handleHomeKeyDown(event: KeyboardEvent) {
  const target = event.target as HTMLElement | null;
  if (target?.tagName === 'INPUT' || target?.tagName === 'TEXTAREA' || target?.isContentEditable) {
    return;
  }

  if (event.key === 'Tab' && uiStore.inputStack.length === 0) {
    event.preventDefault();
    event.stopPropagation();
    if (uiStore.activePane === 'left-sidebar' || !leftPanelRootRef.value) {
      contentRef.value?.focusContent?.();
    } else {
      uiStore.setActivePane('left-sidebar');
      const albumListRoot = leftPanelRootRef.value.querySelector<HTMLElement>('[data-album-list-root="true"]');
      const folderTreeRoot = albumListRoot?.querySelector<HTMLElement>(
        '[data-selected-album-folder="true"] [data-folder-tree-root="true"]',
      );
      (folderTreeRoot || albumListRoot || leftPanelRootRef.value).focus({ preventScroll: true });
    }
    return;
  }

  if (matchesShortcut('app.search', event, shortcutPlatform)) {
    event.preventDefault();
    event.stopPropagation();
    if (!libraryEmpty.value && !databaseCorrupted.value) {
      if (config.main.sidebarIndex === SIDEBAR.SEARCH && showPanel.value) {
        nextTick(() => (panelRef.value as any)?.focusSearchInput?.());
      } else {
        config.main.sidebarIndex = SIDEBAR.SEARCH;
        showPanel.value = true;
      }
    }
    return;
  }

  if (!matchesShortcut('app.sidebar.toggle', event, shortcutPlatform)) {
    return;
  }

  event.preventDefault();
  event.stopPropagation();
  showPanel.value = !showPanel.value;
}

const doSwitchLibrary = async (libraryId: string) => {
  try {
    isSwitchingLibrary.value = true;
    databaseCorrupted.value = null;

    // Save current library state before switching (preserves the indexing queue)
    await libConfig.save();

    // Prevent auto-save during shutdown of the current library's background work.
    libConfig._initialized = false;

    // Cancel any running indexing before switching
    if (libConfig.index.status > 0 && libConfig.index.albumQueue.length > 0) {
      const queueCopy = [...libConfig.index.albumQueue];
      for (const albumId of queueCopy) {
        await cancelIndexing(albumId);
      }
    }

    // Cancel face indexing if running
    await cancelFaceIndex();

    await switchLibrary(libraryId);

    // Reload library state in-place (no page reload)
    await libConfig.reload();
    appConfig.value = await getAppConfig();
    libraryVersion.value++;
    // Settle the corruption/empty state before notifying, so `library-switched` listeners see a
    // resolved databaseCorrupted (matches onManageLibrariesOk's ordering).
    await checkLibraryEmpty();
    await emit('library-switched');
  } catch (error) {
    libConfig._initialized = true;
    console.error('Failed to switch library:', error);
    // Still settle state after a failed switch so the UI reflects the current library.
    await checkLibraryEmpty();
  } finally {
    isSwitchingLibrary.value = false;
  }
};

const onManageLibrariesOk = async () => {
  const oldLibId = appConfig.value?.current_library_id;
  appConfig.value = await getAppConfig();
  showManageLibraries.value = false;

  if (oldLibId && appConfig.value?.current_library_id !== oldLibId) {
    isSwitchingLibrary.value = true;
    databaseCorrupted.value = null;
    try {
      // The backend has already switched; reload in-place.
      await libConfig.reload();
      libraryVersion.value++;
      await checkLibraryEmpty();
      await emit('library-switched');
    } finally {
      isSwitchingLibrary.value = false;
    }
  }
};

const onManageLibrariesUpdated = async () => {
  appConfig.value = await getAppConfig();
};

// click sidebar
function clickSidebar(index: number) {
  // While the library is corrupt the panel <component> is unmounted; ignore navigation so we don't
  // silently mutate the persisted sidebarIndex and dead-end in a blank pane.
  if (databaseCorrupted.value) return;
  activateMainPanel();
  if (libraryEmpty.value && index !== SIDEBAR.ALBUM) return;
  showPanel.value = true;
  config.main.sidebarIndex = index;
}

function activateMainPanel() {
  libConfig.activePane = 'main';
}

// Dragging the splitter
function startDraggingSplitter(event: MouseEvent) {
  if(!leftPanelLayoutExpanded.value) return; // no expanded left pane

  isDraggingSplitter.value = true;
  document.addEventListener('mousemove', handleMouseMove);
  document.addEventListener('mouseup', stopDraggingSplitter);
}

// Stop dragging the splitter
function stopDraggingSplitter(event: MouseEvent) {
  isDraggingSplitter.value = false;
  document.removeEventListener('mousemove', handleMouseMove);
  document.removeEventListener('mouseup', stopDraggingSplitter);
}

// Handle mouse move event
function handleMouseMove(event: MouseEvent) {
  if (isDraggingSplitter.value) {
    const pointerX = event.clientX;
    const maxLeftPaneWidth = window.innerWidth / 2;
    const scale = Number(config.settings.scale || 1);
    config.leftPanel.width = Math.round(Math.max(208, Math.min(pointerX, maxLeftPaneWidth, 320)) / scale) - 5;
  }
}

const collectionTrayStyle = computed(() => {
  if (!config.collectionTray.expanded) return {};
  return { height: `${config.collectionTray.height}px` };
});

const showBottomCollectionTray = computed(() =>
  showPanel.value &&
  !libraryEmpty.value
);

function toggleCollectionTray() {
  config.collectionTray.expanded = !config.collectionTray.expanded;
}

function startDraggingCollectionSplitter(event: MouseEvent) {
  if (!config.collectionTray.expanded) return;
  event.preventDefault();
  isDraggingCollectionSplitter.value = true;
  document.addEventListener('mousemove', handleCollectionMouseMove);
  document.addEventListener('mouseup', stopDraggingCollectionSplitter);
}

function stopDraggingCollectionSplitter() {
  isDraggingCollectionSplitter.value = false;
  document.removeEventListener('mousemove', handleCollectionMouseMove);
  document.removeEventListener('mouseup', stopDraggingCollectionSplitter);
}

function handleCollectionMouseMove(event: MouseEvent) {
  if (!isDraggingCollectionSplitter.value || !leftPanelRootRef.value) return;
  const rect = leftPanelRootRef.value.getBoundingClientRect();
  const headerHeight = 52;
  const minMainPanelHeight = 160;
  const minTrayHeight = 120;
  const maxTrayHeight = Math.max(minTrayHeight, rect.height - headerHeight - minMainPanelHeight);
  const nextHeight = rect.bottom - event.clientY - 2;
  config.collectionTray.height = Math.max(minTrayHeight, Math.min(nextHeight, maxTrayHeight));
}

/// click settings icon
async function clickSettings(tabIndex?: number) {
  if (typeof tabIndex === 'number') {
    config.settings.tabIndex = tabIndex;
    await emit('settings-settingsTabIndex-changed', tabIndex);
  }

  // Reuse an existing settings window if it can be shown; otherwise destroy it
  // and create a fresh one. Re-showing a closed transparent window can fail
  // silently on Windows, so never swallow the failure.
  let settingsWindow: WebviewWindow | null = null;
  try {
    settingsWindow = await WebviewWindow.getByLabel('settings');
  } catch (error) {
    console.error('Failed to look up settings window:', error);
  }

  if (settingsWindow) {
    try {
      if (isWin && await settingsWindow.isMinimized()) {
        await settingsWindow.unminimize();
      }
      await settingsWindow.show();
      if (isWin) {
        await settingsWindow.setFocus();
      }
      return;
    } catch (error) {
      console.error('Failed to show existing settings window, recreating:', error);
      try {
        await settingsWindow.destroy();
      } catch (destroyError) {
        console.error('Failed to destroy stale settings window:', destroyError);
      }
    }
  }

  const options: any = {
    url: '/settings',
    title: 'Settings',
    width: Math.round(SETTINGS_BASE_WIDTH * getSettingsWindowScale()),
    height: Math.round(SETTINGS_BASE_HEIGHT * getSettingsWindowScale()),
    minWidth: Math.round(SETTINGS_BASE_WIDTH * getSettingsWindowScale()),
    minHeight: Math.round(SETTINGS_BASE_HEIGHT * getSettingsWindowScale()),
    resizable: true,
    maximizable: false,
    visible: false, // Start hidden, will show after mount
    transparent: true, // Prevent white flash on show (Tauri 2.x workaround)
    decorations: isMac, // true for macOS, false for Windows
    ...(isMac && {
      titleBarStyle: 'Overlay',
      hiddenTitle: true,
      minimizable: false,
    }),
  };

  // create a new settings window
  const newSettingsWindow = new WebviewWindow('settings', options);

  newSettingsWindow.once('tauri://created', () => {
    console.log('settings window created');
  });
}

function getSettingsWindowScale() {
  return SCALE_VALUES.find((item) => item === Number(config.settings.scale)) ?? 1;
}

</script>
