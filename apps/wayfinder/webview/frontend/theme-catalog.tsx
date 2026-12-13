import { createEffect, createMemo, createSignal, For } from 'solid-js';
import { Icon } from './icons';

export type ThemeMode = 'light' | 'dark';
export type AppearanceMode = ThemeMode | 'system';
export type ThemePreset = {
  id: string;
  name: string;
  light: boolean;
  canvas: string;
  surface: string;
  accent: string;
};
export type Appearance = { mode: AppearanceMode; light: string; dark: string };

export const defaultAppearance = (mode: AppearanceMode = 'system'): Appearance => ({
  mode,
  light: 'base-light',
  dark: 'base-dark',
});

export const builtinThemes: ThemePreset[] = [
  {
    id: 'base-light',
    name: 'Wayfinder Light',
    light: true,
    canvas: '#fcfcf9',
    surface: '#fcfcf9',
    accent: '#006451',
  },
  {
    id: 'base-dark',
    name: 'Wayfinder Dark',
    light: false,
    canvas: '#17221f',
    surface: '#17221f',
    accent: '#72dec1',
  },
  {
    id: 'moonlight',
    name: 'Moonlight Silver',
    light: true,
    canvas: '#f2f3f8',
    surface: '#ffffff',
    accent: '#4637a7',
  },
  {
    id: 'amethyst',
    name: 'Royal Amethyst',
    light: false,
    canvas: '#151722',
    surface: '#1e2130',
    accent: '#c5baff',
  },
];

function paletteText(color: string) {
  const hex = color.slice(1);
  const channels = [0, 2, 4].map((offset) => {
    const value = Number.parseInt(hex.slice(offset, offset + 2), 16) / 255;
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  });
  return channels[0] * 0.2126 + channels[1] * 0.7152 + channels[2] * 0.0722 > 0.179 ? '#000000' : '#ffffff';
}

export function applyAppearance(mode: ThemeMode, preset: ThemePreset | undefined) {
  const root = document.documentElement;
  root.dataset.theme = mode;
  const names = ['--palette-canvas', '--palette-surface', '--palette-accent', '--palette-on-accent'];
  if (preset && !preset.id.startsWith('base-')) {
    root.dataset.palette = preset.id;
    const values = [preset.canvas, preset.surface, preset.accent, paletteText(preset.accent)];
    names.forEach((name, index) => root.style.setProperty(name, values[index]));
  } else {
    delete root.dataset.palette;
    names.forEach((name) => root.style.removeProperty(name));
  }
}

function Swatches(props: { preset: ThemePreset }) {
  return (
    <span class="theme-swatches" aria-hidden="true">
      {[props.preset.canvas, props.preset.surface, props.preset.accent].map((color) => (
        <span style={{ 'background-color': color }} />
      ))}
    </span>
  );
}

export function ThemeCatalog(props: {
  themes: ThemePreset[];
  appearance: Appearance;
  select: (preset: ThemePreset) => void;
  chooseMode: (mode: AppearanceMode) => void;
  preview: ThemePreset | null;
  busy: boolean;
  apply: () => void;
  cancel: () => void;
}) {
  const [query, setQuery] = createSignal('');
  let origin: HTMLButtonElement | null = null;
  let applyButton: HTMLButtonElement | undefined;
  let moveFocus = false;
  createEffect(() => {
    if (props.preview && moveFocus) {
      applyButton?.focus({ preventScroll: true });
      moveFocus = false;
    }
    if (!props.preview && origin) {
      if (document.activeElement === document.body && origin.closest('details')?.open)
        origin.focus({ preventScroll: true });
      origin = null;
    }
  });
  const shown = createMemo(() => {
    const term = query().trim().toLocaleLowerCase();
    return props.themes.filter((preset) => preset.name.toLocaleLowerCase().includes(term));
  });
  return (
    <section class="settings-section">
      <h2 id="setting-appearance" tabIndex={-1}>
        Appearance
      </h2>
      <div class="setting">
        <div>
          <strong>Theme</strong>
          <p>The toolbar recalls your last light and dark palettes.</p>
        </div>
        <div class="row">
          {(['system', 'light', 'dark'] as const).map((mode) => (
            <button
              type="button"
              class={`btn ${props.appearance.mode === mode ? 'selected' : ''}`}
              disabled={props.busy}
              aria-pressed={props.appearance.mode === mode}
              onClick={() => props.chooseMode(mode)}
            >
              {mode !== 'system' && <Icon name={mode === 'light' ? 'sun' : 'moon'} size="sm" />}
              {mode === 'system' ? 'System' : mode === 'light' ? 'Light' : 'Dark'}
            </button>
          ))}
        </div>
      </div>
      <details
        class="theme-catalog"
        onToggle={(event) => {
          if (!event.currentTarget.open && props.preview && !props.busy) props.cancel();
        }}
      >
        <summary>
          Browse themes <span class="count">{props.themes.length}</span>
        </summary>
        {props.preview && (
          <div class="theme-preview">
            <div role="status">
              <strong>Previewing {props.preview?.name}</strong>
              <small>
                {props.appearance.mode === 'system'
                  ? 'Apply saves this palette for its light or dark mode.'
                  : 'Apply to use this palette after closing Settings.'}
              </small>
            </div>
            <div class="row">
              <button class="btn" type="button" onClick={() => props.cancel()} disabled={props.busy}>
                Cancel preview
              </button>
              <button
                class="btn primary"
                type="button"
                ref={applyButton}
                disabled={props.busy}
                onClick={() => props.apply()}
              >
                {props.busy ? 'Saving…' : 'Apply theme'}
              </button>
            </div>
          </div>
        )}
        <label class="dialog-search">
          <Icon name="search" size="sm" />
          <span class="sr-only">Search themes</span>
          <input
            type="search"
            placeholder="Search themes"
            value={query()}
            onInput={(event) => setQuery(event.currentTarget.value)}
          />
        </label>
        {(['light', 'dark'] as const).map((mode) => {
          const items = createMemo(() => shown().filter((preset) => preset.light === (mode === 'light')));
          return (
            <>
              {items().length > 0 && (
                <section
                  class="theme-group"
                  aria-label={mode === 'light' ? 'Light palettes' : 'Dark palettes'}
                >
                  <h3>{mode === 'light' ? 'Light themes' : 'Dark themes'}</h3>
                  <div class="theme-grid">
                    <For each={items()}>
                      {(preset) => (
                        <button
                          type="button"
                          class="theme-option"
                          disabled={props.busy}
                          aria-pressed={props.appearance[mode] === preset.id}
                          data-preview={props.preview?.id === preset.id || undefined}
                          onClick={(event) => {
                            origin = event.currentTarget;
                            if (event.detail === 0 && props.preview === preset)
                              applyButton?.focus({ preventScroll: true });
                            else moveFocus = event.detail === 0;
                            props.select(preset);
                          }}
                        >
                          <Swatches preset={preset} />
                          <span>{preset.name}</span>
                          {props.appearance[mode] === preset.id && <Icon name="check" size="sm" />}
                        </button>
                      )}
                    </For>
                  </div>
                </section>
              )}
            </>
          );
        })}
        {!shown().length && <p class="card-empty">No themes match that search.</p>}
      </details>
    </section>
  );
}
