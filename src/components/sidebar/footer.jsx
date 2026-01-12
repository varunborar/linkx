'use client'

import {
    SidebarFooter,
} from '@/components/ui/sidebar';

import { Button } from '@/components/ui/button'

import { SettingsIcon } from 'lucide-react'
import Link from 'next/link'
import { AccentSelector } from '@/components/theme/accent-selector'
import { ThemeSelector } from '@/components/theme/theme-selector'

export default function AppSidebarFooter() {
    return (
        <SidebarFooter>
            <AccentSelector />
            <ThemeSelector />
            <Button asChild variant="outline"> 
                <Link href="/settings">
                    <SettingsIcon className="size-4" />
                    Settings
                </Link>
            </Button>
        </SidebarFooter>
    )
}