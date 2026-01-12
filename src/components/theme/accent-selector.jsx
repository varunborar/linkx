'use client';

import { useTheme } from 'next-themes';
import { ColorPicker } from '@/components/color-picker/color-picker';
import { useEffect, useState } from 'react';

// Color conversion utilities: Hex to OKLCH
function hexToRgb(hex) {
  const r = parseInt(hex.slice(1, 3), 16) / 255
  const g = parseInt(hex.slice(3, 5), 16) / 255
  const b = parseInt(hex.slice(5, 7), 16) / 255
  return [r, g, b]
}

function rgbToLinear(rgb) {
  return rgb.map(val => {
    if (val <= 0.04045) {
      return val / 12.92
    }
    return Math.pow((val + 0.055) / 1.055, 2.4)
  })
}

function linearToOklab(linear) {
  const [r, g, b] = linear
  
  const l = 0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b
  const m = 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b
  const s = 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b

  const l_ = Math.cbrt(l)
  const m_ = Math.cbrt(m)
  const s_ = Math.cbrt(s)

  return [
    0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_,
    1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_,
    0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_,
  ]
}

function oklabToOklch(oklab) {
  const [L, a, b] = oklab
  
  const C = Math.sqrt(a * a + b * b)
  let h = Math.atan2(b, a) * (180 / Math.PI)
  
  if (h < 0) {
    h += 360
  }
  
  return { L, C, h }
}

function hexToOklch(hex) {
  const rgb = hexToRgb(hex)
  const linear = rgbToLinear(rgb)
  const oklab = linearToOklab(linear)
  return oklabToOklch(oklab)
}

function oklchToString(L, C, h) {
  return `oklch(${L.toFixed(2)} ${C.toFixed(2)} ${h.toFixed(1)})`
}

export function AccentSelector() {

    const { resolvedTheme } = useTheme();
    const [accent, setAccent] = useState(resolvedTheme === 'dark' ? '#3b82f6' : '#000000');

    const getAccentColors = (hexColor, theme) => {
        // Convert hex to oklch to extract L, C, and h values
        const { L, C, h } = hexToOklch(hexColor)
        
        if (theme === 'dark') {
            // Dark theme: adjust L and C values from base
            return {
                primary: oklchToString(Math.min(0.95, L + 0.1), Math.min(0.2, C + 0.05), h),
                primaryForeground: oklchToString(Math.max(0.1, L - 0.5), Math.min(0.2, C + 0.05), h),
                ring: oklchToString(Math.min(0.9, L + 0.05), Math.min(0.2, C + 0.05), h),
                accent: oklchToString(Math.max(0.2, L - 0.3), Math.min(0.2, C + 0.05), h),
                accentForeground: oklchToString(Math.min(0.95, L + 0.4), Math.max(0.05, C - 0.05), h),
            }
        } else {
            // Light theme: adjust L and C values from base
            return {
                primary: oklchToString(Math.min(0.95, L + 0.15), Math.min(0.25, C + 0.1), h),
                primaryForeground: oklchToString(Math.min(0.95, L + 0.25), Math.max(0.05, C - 0.05), h),
                ring: oklchToString(Math.min(0.95, L + 0.1), Math.min(0.2, C + 0.05), h),
                accent: oklchToString(Math.min(0.99, L + 0.3), Math.max(0.02, C - 0.5), h),
                accentForeground: oklchToString(Math.max(0.15, L - 0.5), Math.min(0.2, C + 0.05), h),
            }
        }
    }
    
    const applyAccentColor = (color, theme) => {
        const colors = getAccentColors(color, theme);
        
        const root = document.documentElement;

        root.style.setProperty('--primary', colors.primary);
        root.style.setProperty('--accent', colors.accent);
        root.style.setProperty('--ring', colors.ring);
    }

    useEffect(() => {
        applyAccentColor(accent, resolvedTheme);
    }, [accent, resolvedTheme]);

    return (
        <ColorPicker value={accent} onChange={setAccent} />
    )
};