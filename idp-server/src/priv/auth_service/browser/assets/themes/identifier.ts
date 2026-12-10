import { definePreset } from '@openng/optimus-ui-themes';
import Material from '@openng/optimus-ui-themes/material';
const CONTROL_HEIGHT = '44px';
const CONTROL_FONT = '12px';

// success / warn / secondary aren't in Identifier but password, toast and chip buttons use them.
// They alias core palettes, so no existing color changes.
const ref = (c: string) =>
  Object.fromEntries(
    [50, 100, 200, 300, 400, 500, 600, 700, 800, 900, 950].map((n) => [n, `{${c}.${n}}`]),
  );

const toastSeverity = (accent: string, tint: number) => ({
  background: `color-mix(in srgb, ${accent} ${tint}%, {surface.100})`,
  borderColor: accent,
  color: accent,
  detailColor: '{text.color}',
  closeButton: {
    hoverBackground: `color-mix(in srgb, ${accent} 20%, transparent)`,
    focusRing: { color: accent, shadow: 'none' },
  },
});
const matrixScheme = {
  surface: {
    0: '#1a1a1e',
    50: '#1e1e1e',
    100: '#242436',
    200: '#2a2a40',
    300: '#32324a',
    400: '#3d3d55',
    500: '#4a4a62',
    600: '#606070',
    700: '#808090',
    800: '#a0a0b0',
    900: '#c0c0cc',
    950: '#e0e0e8',
    ground: '{surface.50}',
    section: '{surface.50}',
    card: '{surface.50}',
    overlay: '{surface.200}',
    border: '{surface.300}',
    hover: '{surface.400}',
  },
  primary: {
    color: '{primary.400}',
    contrastColor: '#000000',
    hoverColor: '{primary.300}',
    activeColor: '{primary.200}',
  },
  text: {
    color: '#70ff9e',
    hoverColor: '#5abb6e',
    mutedColor: '#00cc33',
    hoverMutedColor: '#00ff41',
  },
};

const Identifier = definePreset(Material, {
  semantic: {
    primary: {
      50: '#f0fff4',
      100: '#dcffe8',
      200: '#b0ffd0',
      300: '#70ff9e',
      400: '#00ff41', // classic matrix green
      500: '#00cc33',
      600: '#009926',
      700: '#007a1e',
      800: '#005c16',
      900: '#003d0f',
      950: '#001f07',
    },
    danger: {
      50: '#fff0f0',
      100: '#ffdcdc',
      200: '#ffb0b0',
      300: '#ff7070',
      400: '#ff2424',
      500: '#e60000',
      600: '#b30000',
      700: '#8a0000',
      800: '#660000',
      900: '#400000',
      950: '#200000',
    },
    colorScheme: {
      light: matrixScheme,
      dark: matrixScheme,
    },
  },

  components: {
    button: {
      borderRadius: '3.2px',
      paddingX: '20px',
      paddingY: '12px',
      css: () => `
      .p-button {
        font-size: 13px;
        color: var(--i-primary-contrast-color);
        min-width: 0;
        max-width: 100%;
      }
      .p-button .p-button-label {
        min-width: 0;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
      }
      .p-button-text {
        color: var(--i-primary-color);
        background: transparent;
        border-color: transparent;
      }
      .p-button-text:not(:disabled):active {
        background: color-mix(in srgb, var(--i-primary-color) 25%, transparent);
      }
      .p-button-outlined {
        background: transparent;
        color: var(--i-primary-color);
        border: 1px solid var(--i-primary-color);
      }
      .p-button-outlined:not(:disabled):active {
        background: color-mix(in srgb, var(--i-primary-color) 25%, transparent);
      }
      .p-button.theme-btn {
        width: 36px;
        height: 36px;
        border-radius: 8px;
        background: transparent;
        color: var(--i-text-color);
        box-shadow: none;
        padding: auto;
      }
      .p-button.theme-btn:not(:disabled):active {
        background: var(--i-surface-200);
        transform: scale(0.94);
      }
      .p-button.theme-btn:focus-visible {
        outline: 2px solid var(--i-primary-color);
        outline-offset: 2px;
      }
      .p-button.theme-btn .p-button-icon {
        color: inherit;
        font-size: 18px;
        font-weight: 400;
      }
      .p-button.chip {
        --tag-color: var(--i-secondary-400);
        color: var(--i-text-color);
        background: transparent;
        border: 1px solid var(--tag-color);
        box-shadow: none;
        transition: background-color 150ms ease, border-color 150ms ease, color 150ms ease;
      }
      .p-button.chip-success   { --tag-color: var(--i-success-400); }
      .p-button.chip-info      { --tag-color: var(--i-primary-400); }
      .p-button.chip-secondary { --tag-color: var(--i-secondary-400); }
      .p-button.chip-warn      { --tag-color: var(--i-warn-400); }
      .p-button.chip-danger    { --tag-color: var(--i-danger-400); }
      .p-button.chip-clear     { --tag-color: var(--i-primary-400); }
      .p-button.chip .p-button-icon {
        color: color-mix(in srgb, var(--tag-color) 95%, black);
      }
      .p-button.chip.is-active {
        background: color-mix(in srgb, var(--tag-color) 35%, transparent);
      }
      .p-button.chip:not(:disabled):active,
      .p-button.chip.is-active:not(:disabled):active {
        background: color-mix(in srgb, var(--tag-color) 85%, transparent);
      }
      .p-button.p-button-sm {
        height: 24px;
        border-radius: 6px;
        font-size: 11px;
      }
      .p-button.p-button-sm .p-button-icon { font-size: 13px; font-weight: 500; }
      .p-button.p-button-lg {
        height: 44px;
        border-radius: 8px;
        font-size: 15px;
      }
      .p-button.p-button-lg .p-button-icon { font-size: 17px; }
      .p-button.p-button-rounded { border-radius: 32px; }

      @media (hover: hover) {
        .p-button:not(:disabled):hover {
          background: var(--i-primary-hover-color);
          color: var(--i-primary-contrast-color);
        }
        .p-button-danger:not(:disabled):hover {
          background: color-mix(in srgb, var(--i-danger-300) 25%, var(--i-danger-100));
          border-color: var(--i-danger-600);
          color: var(--i-danger-600);
        }
        .p-button-text:not(:disabled):hover {
          background: color-mix(in srgb, var(--i-primary-color) 15%, transparent);
          color: var(--i-primary-hover-color);
        }
        .p-button-outlined:not(:disabled):hover {
          background: color-mix(in srgb, var(--i-primary-color) 15%, transparent);
          color: var(--i-primary-hover-color);
          border-color: var(--i-primary-hover-color);
        }
        .p-button.theme-btn:not(:disabled):hover {
          background: color-mix(in srgb, var(--i-primary-color) 15%, transparent);
        }
        .p-button.chip:not(:disabled):hover {
          background: color-mix(in srgb, var(--tag-color) 30%, transparent);
        }
        .p-button.chip.is-active:not(:disabled):hover {
          background: color-mix(in srgb, var(--tag-color) 38%, transparent);
        }
      }
    `,
    } as any,

    iconfield: {
      css: () => `
        .p-iconfield { position: relative; display: block; }
      `,
    } as any,

    inputicon: {
      css: () => `
        p-inputicon {
          position: absolute !important;
          top: 50% !important;
          transform: translateY(-50%) !important;
          display: flex !important;
          align-items: center;
          line-height: 1;
          margin: 0 !important;
          color: var(--i-text-muted-color);
        }
        p-inputicon:first-of-type { left: 0.9rem; }
        p-inputicon:last-of-type:not(:first-of-type) {
          right: 0.9rem;
          left: auto;
          cursor: pointer;
          padding: 0.4rem;
          border-radius: 50%;
          color: var(--i-primary-400);
          transition: background 0.15s, color 0.15s, transform 0.15s;
        }
        p-inputicon:last-of-type:not(:first-of-type):hover {
          background: color-mix(in srgb, var(--i-primary-color) 15%, transparent);
          color: var(--i-primary-color);
          transform: translateY(-50%) scale(1.15);
        }
        p-inputicon:last-of-type:not(:first-of-type):active {
          transform: translateY(-50%) scale(0.95);
        }
      `,
    } as any,

    inputtext: {
      root: {
        background: '{surface.100}',
        color: '{text.color}',
        placeholderColor: '{text.mutedColor}',
        borderColor: '{surface.300}',
        hoverBorderColor: '{primary.color}',
        focusBorderColor: '{primary.color}',
        invalidColor: '{danger.400}',
        margin: '0px',
        paddingX: '10px',
        paddingY: '0px',
        borderRadius: '4px',
        focusRing: {
          width: '0',
          style: 'none',
          color: 'transparent',
          shadow: '0 0 8px color-mix(in srgb, var(--i-primary-color) 50%, transparent)',
        },
      },
      css: () => `
        .p-inputtext:not(textarea),
        .p-inputnumber-input {
          height: ${CONTROL_HEIGHT};
          box-sizing: border-box;
          font-size: ${CONTROL_FONT};
        }
        .p-inputnumber { width: 100%; }
        textarea.p-inputtext { padding: 4px 6px; }

        .p-inputtext {
          width: 100%;
          font-family: var(--i-font-family);
          transition: all 0.2s;
        }
        .p-inputtext:focus {
          outline: none;
          border-color: var(--i-primary-color);
          box-shadow: 0 0 12px color-mix(in srgb, var(--i-primary-color) 50%, transparent);
        }
    `,
    } as any,

    textarea: {
      root: {
        background: '{surface.100}',
        color: '{text.color}',
        placeholderColor: '{text.mutedColor}',
        borderColor: '{surface.300}',
        hoverBorderColor: '{primary.color}',
        focusBorderColor: '{primary.color}',
        borderRadius: '4px',
        paddingX: '12px',
        paddingY: '8px',
        focusRing: {
          width: '0',
          style: 'none',
          color: 'transparent',
          shadow: '0 0 8px color-mix(in srgb, var(--i-primary-color) 50%, transparent)',
        },
      },
      css: () => `
      .p-textarea {
        font-family: inherit;
        font-size: ${CONTROL_FONT};
        line-height: 1.4;
        width: 100%;
        box-sizing: border-box;
      }
    `,
    } as any,

    inputgroup: {
      addon: {
        background: '{surface.100}',
        borderColor: '{surface.300}',
        color: '{text.mutedColor}',
      },
    } as any,

    iftalabel: {
      root: {
        fontSize: '10px',
        color: '{text.mutedColor}',
        focusColor: '{primary.400}',
        invalidColor: '{danger.400}',
        margin: '0px',
        padding: '0px',
      },
      css: () => `
      .p-iftalabel { display: block; width: 100%; }
      .p-iftalabel .p-inputtext,
      .p-iftalabel .p-select,
      .p-iftalabel .p-inputnumber { width: 100%; }
    `,
    } as any,

    select: {
      root: {
        background: '{surface.100}',
        borderColor: '{surface.300}',
        color: '{text.color}',
        hoverBorderColor: '{primary.color}',
        focusBorderColor: '{primary.color}',
        placeholderColor: '{text.mutedColor}',
        borderRadius: '4px',
        paddingX: '12px',
        paddingY: '12px',
        margin: '0px',
        padding: '0px',
        focusRing: {
          width: '0',
          style: 'none',
          color: 'transparent',
          shadow: '0 0 8px color-mix(in srgb, var(--i-primary-color) 50%, transparent)',
        },
      },
      dropdown: {
        width: '40px',
        color: '{text.mutedColor}',
        hoverColor: '{primary.color}',
      },
      overlay: {
        background: '{surface.100}',
        borderColor: '{primary.color}',
        borderRadius: '4px',
        color: '{text.color}',
        shadow: '0 0 8px color-mix(in srgb, var(--i-primary-color) 40%, transparent)',
      },
      option: {
        color: '{text.color}',
        background: '{surface.100}',
        focusBackground: '{surface.300}',
        focusColor: '{primary.300}',
        selectedBackground: '{primary.color}',
        selectedColor: '{primary.contrastColor}',
        selectedFocusBackground: '{primary.300}',
        selectedFocusColor: '{primary.contrastColor}',
        borderRadius: '4px',
        padding: '8px 12px',
      },
      optionGroup: {
        background: '{surface.200}',
        color: '{text.mutedColor}',
        padding: '8px 12px',
      },
      emptyMessage: { padding: '8px 12px' },
      css: () => `
      .p-select {
        display: flex;
        width: 100%;
        align-items: center;
        height: ${CONTROL_HEIGHT};
        font-size: ${CONTROL_FONT};
      }
      .p-select-label { font-size: ${CONTROL_FONT}; }
      .p-select-overlay { margin-top: 4px; font-size: ${CONTROL_FONT}; }
      .p-select-overlay .p-select-filter {
        height: auto;
        font-size: ${CONTROL_FONT};
        padding: 8px 12px;
        padding-inline-start: 2.5rem;
      }
    `,
    } as any,

    password: {
      overlay: {
        background: '{surface.100}',
        borderColor: '{primary.color}',
        borderRadius: '4px',
        color: '{text.color}',
        padding: '12px',
        shadow: '0 0 8px color-mix(in srgb, var(--i-primary-color) 40%, transparent)',
      },
      meter: { background: '{surface.300}' },
      icon: {
        color: '{text.color}',
        focusColor: '{text.color}',
      },
      strength: {
        weakBackground: '{danger.400}',
        mediumBackground: '{warn.400}',
        strongBackground: '{success.400}',
      },
      css: () => `
      .p-password .p-password-toggle-mask-icon,
      .p-password .p-icon,
      .p-password svg {
        color: var(--i-primary-color) !important;
        fill: currentColor;
        cursor: pointer;
      }
      .p-password-meter-text {
        font-size: ${CONTROL_FONT};
      }
    `,
    } as any,

    message: {
      css: () => `.p-message { font-size: 11px; }`,
    } as any,

    datatable: {
      headerBorderColor: '{primary.400}',
      css: () => `.p-datatable { font-size: 12px; }`,
    } as any,

    divider: {
      css: () => `
      .p-divider { margin: 6px 0 6px 0; }
      .p-divider.auto { margin: auto; }
    `,
    } as any,

    tooltip: {
      root: {
        maxWidth: 'none',
        gutter: '6px',
        shadow: '0 0 8px color-mix(in srgb, var(--i-primary-color) 35%, transparent)',
        padding: '6px 10px',
        borderRadius: '4px',
        background: '{surface.300}',
        color: '{text.color}',
      },
      css: () => `
      .p-tooltip { width: max-content; max-width: calc(100vw - 16px); }
      .p-tooltip-text {
        font-size: 11px;
        font-weight: 600;
        line-height: 1.4;
        white-space: pre-line;
      }
    `,
    } as any,

    card: {
      root: { borderRadius: '10px' },
      body: { padding: '8px' },
    } as any,

    toast: {
      root: { blur: '0' },
      icon: { size: '16px' },
      colorScheme: {
        // severity tokens must live under colorScheme; Identifier has one mode, so only `light` is set
        light: {
          info: toastSeverity('{primary.400}', 12),
          success: toastSeverity('{success.400}', 12),
          warn: toastSeverity('{warn.400}', 12),
          error: toastSeverity('{danger.400}', 12),
        },
      },
      css: () => `
      .p-toast-message-icon,
      .p-toast-message-icon svg { width: 16px; height: 16px; font-size: 16px; }
      .p-toast-close-icon { width: 12px; height: 12px; font-size: 12px; }
    `,
    } as any,

    dialog: {
      root: { background: '{surface.100}', color: '{text.color}' },
    } as any,
  },
});

export default Identifier;
