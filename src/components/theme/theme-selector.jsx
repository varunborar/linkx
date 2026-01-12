'use client'

import { useTheme } from 'next-themes';
import { Moon, Sun, Laptop, ChevronDown } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from '@/components/ui/dropdown-menu';
import { useEffect, useState } from 'react';


const themeOptions = [
    { label: 'Light', value: 'light', icon: <Sun className="size-4" /> },
    { label: 'Dark', value: 'dark', icon: <Moon className="size-4" /> },
    { label: 'System', value: 'system', icon: <Laptop className="size-4" /> },
]

export function ThemeSelector() {
    const { theme, setTheme } = useTheme();
    const [mounted, setMounted] = useState(false);
    
    useEffect(() => {
        setMounted(true);
    }, []);
    
    // Prevent hydration mismatch by using default icon until mounted
    const currentTheme = mounted ? theme : 'system';
    const currentIcon = themeOptions.find(option => option.value === currentTheme)?.icon || themeOptions[2].icon;
    
    return (
        <DropdownMenu>
            <DropdownMenuTrigger asChild>
                <Button 
                    variant="outline" 
                    className="w-full justify-start"  
                    size="default"
                >
                    {currentIcon}
                    <span>{currentTheme.charAt(0).toUpperCase() + currentTheme.slice(1)}</span>
                    <ChevronDown className="size-4 ml-auto" />
                </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent>
                {themeOptions.map(option => (
                    <DropdownMenuItem key={option.value} onClick={() => setTheme(option.value)}>
                        {option.icon}
                        {option.label}
                    </DropdownMenuItem>
                ))}
            </DropdownMenuContent>
        </DropdownMenu>
    )
}