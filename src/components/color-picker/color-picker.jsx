'use client'

import { useState, useRef, useEffect, useCallback } from 'react'
import { Input } from '@/components/ui/input'
import { Button } from '@/components/ui/button'
import { Popover, PopoverTrigger, PopoverContent } from '@/components/ui/popover'
import { cn } from '@/lib/utils'

// Color conversion utilities
function hexToHsl(hex) {
  const r = parseInt(hex.slice(1, 3), 16) / 255
  const g = parseInt(hex.slice(3, 5), 16) / 255
  const b = parseInt(hex.slice(5, 7), 16) / 255

  const max = Math.max(r, g, b)
  const min = Math.min(r, g, b)
  let h, s, l = (max + min) / 2

  if (max === min) {
    h = s = 0
  } else {
    const d = max - min
    s = l > 0.5 ? d / (2 - max - min) : d / (max + min)
    switch (max) {
      case r: h = ((g - b) / d + (g < b ? 6 : 0)) / 6; break
      case g: h = ((b - r) / d + 2) / 6; break
      case b: h = ((r - g) / d + 4) / 6; break
    }
  }

  return { h: h * 360, s: s * 100, l: l * 100 }
}

function hslToHex(h, s, l) {
  h /= 360
  s /= 100
  l /= 100

  let r, g, b

  if (s === 0) {
    r = g = b = l
  } else {
    const hue2rgb = (p, q, t) => {
      if (t < 0) t += 1
      if (t > 1) t -= 1
      if (t < 1/6) return p + (q - p) * 6 * t
      if (t < 1/2) return q
      if (t < 2/3) return p + (q - p) * (2/3 - t) * 6
      return p
    }

    const q = l < 0.5 ? l * (1 + s) : l + s - l * s
    const p = 2 * l - q
    r = hue2rgb(p, q, h + 1/3)
    g = hue2rgb(p, q, h)
    b = hue2rgb(p, q, h - 1/3)
  }

  const toHex = (x) => {
    const hex = Math.round(x * 255).toString(16)
    return hex.length === 1 ? '0' + hex : hex
  }

  return `#${toHex(r)}${toHex(g)}${toHex(b)}`
}

function isValidHex(hex) {
  return /^#([A-Fa-f0-9]{6}|[A-Fa-f0-9]{3})$/.test(hex)
}

function ColorPickerContent({ 
  hexColor,
  onChange,
  onBlur,
  className 
}) {
  const [isDragging, setIsDragging] = useState(false)
  const [isDraggingHue, setIsDraggingHue] = useState(false)
  const gradientRef = useRef(null)
  const hueRef = useRef(null)

  const hsl = hexToHsl(hexColor)
  const { h, s, l } = hsl

  const updateColor = useCallback((newH, newS, newL) => {
    const newHex = hslToHex(newH, newS, newL)
    onChange?.(newHex)
  }, [onChange])

  const handleGradientClick = useCallback((e) => {
    if (!gradientRef.current) return
    
    const rect = gradientRef.current.getBoundingClientRect()
    const x = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width))
    const y = Math.max(0, Math.min(1, (e.clientY - rect.top) / rect.height))
    
    updateColor(h, x * 100, (1 - y) * 100)
  }, [h, updateColor])

  const handleGradientMouseDown = useCallback((e) => {
    setIsDragging(true)
    handleGradientClick(e)
  }, [handleGradientClick])

  const handleMouseMove = useCallback((e) => {
    if (isDragging && gradientRef.current) {
      handleGradientClick(e)
    } else if (isDraggingHue && hueRef.current) {
      const rect = hueRef.current.getBoundingClientRect()
      const y = Math.max(0, Math.min(1, (e.clientY - rect.top) / rect.height))
      const newH = y * 360
      updateColor(newH, s, l)
    }
  }, [isDragging, isDraggingHue, handleGradientClick, s, l, updateColor])

  const handleMouseUp = useCallback(() => {
    setIsDragging(false)
    setIsDraggingHue(false)
  }, [])

  useEffect(() => {
    if (isDragging || isDraggingHue) {
      window.addEventListener('mousemove', handleMouseMove)
      window.addEventListener('mouseup', handleMouseUp)
      return () => {
        window.removeEventListener('mousemove', handleMouseMove)
        window.removeEventListener('mouseup', handleMouseUp)
      }
    }
  }, [isDragging, isDraggingHue, handleMouseMove, handleMouseUp])

  const handleHueClick = useCallback((e) => {
    if (!hueRef.current) return
    
    const rect = hueRef.current.getBoundingClientRect()
    const y = Math.max(0, Math.min(1, (e.clientY - rect.top) / rect.height))
    const newH = y * 360
    updateColor(newH, s, l)
  }, [s, l, updateColor])

  const handleHueMouseDown = useCallback((e) => {
    setIsDraggingHue(true)
    handleHueClick(e)
  }, [handleHueClick])

  const handleHexChange = useCallback((e) => {
    const newHex = e.target.value
    if (newHex.length <= 7) {
      if (isValidHex(newHex)) {
        onChange?.(newHex)
      } else {
        // Allow typing invalid hex temporarily
        onChange?.(newHex)
      }
    }
  }, [onChange])


  const gradientStyle = {
    background: `
      linear-gradient(to top, 
        hsl(${h}, 100%, 0%) 0%,
        hsl(${h}, 100%, 50%) 50%,
        hsl(${h}, 100%, 100%) 100%
      ),
      linear-gradient(to right, 
        white 0%,
        transparent 100%
      )
    `
  }

  const hueGradient = {
    background: `linear-gradient(to bottom, 
      hsl(0, 100%, 50%), 
      hsl(60, 100%, 50%), 
      hsl(120, 100%, 50%), 
      hsl(180, 100%, 50%), 
      hsl(240, 100%, 50%), 
      hsl(300, 100%, 50%), 
      hsl(360, 100%, 50%)
    )`
  }

  const pickerPosition = {
    left: `${s}%`,
    top: `${100 - l}%`
  }

  const huePosition = {
    top: `${(h / 360) * 100}%`
  }

  return (
    <div className={cn("flex flex-col gap-4", className)}>
      <div className="flex gap-4">
        {/* Gradient Area */}
        <div className="relative flex-1">
          <div
            ref={gradientRef}
            className="relative h-64 w-full cursor-crosshair rounded-lg border border-border overflow-hidden"
            style={gradientStyle}
            onMouseDown={handleGradientMouseDown}
            onClick={handleGradientClick}
          >
            {/* Picker indicator */}
            <div
              className="absolute w-4 h-4 rounded-full border-2 border-white shadow-lg transform -translate-x-1/2 -translate-y-1/2 pointer-events-none"
              style={{
                left: pickerPosition.left,
                top: pickerPosition.top,
                boxShadow: '0 0 0 1px rgba(0,0,0,0.2)'
              }}
            />
          </div>
        </div>

        {/* Hue Slider */}
        <div className="relative">
          <div
            ref={hueRef}
            className="relative h-64 w-8 cursor-pointer rounded-lg border border-border overflow-hidden"
            style={hueGradient}
            onMouseDown={handleHueMouseDown}
            onClick={handleHueClick}
          >
            {/* Hue indicator */}
            <div
              className="absolute left-0 right-0 w-full h-1.5 border-2 border-white shadow-lg transform -translate-y-1/2 pointer-events-none"
              style={{
                top: huePosition.top,
                boxShadow: '0 0 0 1px rgba(0,0,0,0.2)'
              }}
            />
          </div>
        </div>
      </div>

      {/* Hex Input */}
      <div className="flex items-center gap-2">
        <div className="relative flex-1">
          <Input
            type="text"
            value={hexColor}
            onChange={handleHexChange}
            onBlur={onBlur}
            placeholder="#000000"
            className="font-mono pr-10"
          />
          <div
            className="absolute right-2 top-1/2 -translate-y-1/2 w-6 h-6 rounded border border-border pointer-events-none"
            style={{ backgroundColor: isValidHex(hexColor) ? hexColor : '#3b82f6' }}
          />
        </div>
      </div>
    </div>
  )
}

export function ColorPicker({ 
  value = '#3b82f6', 
  onChange,
  className,
  triggerClassName
}) {
  const [hexColor, setHexColor] = useState(() => value)
  const [mounted, setMounted] = useState(false)

  // Set mounted flag after hydration
  useEffect(() => {
    setMounted(true)
  }, [])

  // Update internal state when external value changes
  useEffect(() => {
    if (isValidHex(value)) {
      setHexColor(value)
    }
  }, [value])

  const handleColorChange = useCallback((newHex) => {
    if (isValidHex(newHex)) {
      setHexColor(newHex)
      onChange?.(newHex)
    } else {
      // Allow invalid hex during typing, but don't call onChange
      setHexColor(newHex)
    }
  }, [onChange])

  // Reset to last valid value if invalid on blur
  const handleBlur = useCallback(() => {
    if (!isValidHex(hexColor)) {
      setHexColor(value)
    }
  }, [hexColor, value])

  // Use value prop directly during SSR/initial render to avoid hydration mismatch
  // After mount, use internal state
  const displayColor = mounted 
    ? (isValidHex(hexColor) ? hexColor : (isValidHex(value) ? value : '#3b82f6'))
    : (isValidHex(value) ? value : '#3b82f6')

  return (
    <Popover>
      <PopoverTrigger asChild>
        <Button
          variant="outline"
          className={cn(
            "w-full justify-start text-left font-normal h-10 px-3",
            triggerClassName
          )}
        >
          <div className="flex items-center gap-2 w-full">
            <div
              className="h-4 w-4 rounded border border-border shrink-0"
              style={{ backgroundColor: displayColor }}
            />
            <span className="font-mono text-sm">{displayColor}</span>
          </div>
        </Button>
      </PopoverTrigger>
      <PopoverContent className={cn("w-auto p-4", className)} align="start">
        <ColorPickerContent 
          hexColor={hexColor} 
          onChange={handleColorChange}
          onBlur={handleBlur}
        />
      </PopoverContent>
    </Popover>
  )
}
