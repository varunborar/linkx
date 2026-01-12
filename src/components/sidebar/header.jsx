'use client'

import { LinkIcon } from 'lucide-react';
import {
    SidebarHeader,
} from '@/components/ui/sidebar';

export default function AppSidebarHeader() {
    return (
        <SidebarHeader>
            <div className="flex items-center gap-2 p-2 bg-accent rounded-md">
                <div className="p-2 rounded-md border-1 border-foreground">
                    <LinkIcon className="size-5 text-foreground" />
                </div>
                <h1 className="text-2xl sans-serif">
                    <span className="p-0.5 ml-1">l</span>
                    <span className="p-0.5 ml-1">i</span>
                    <span className="p-0.5 ml-1">n</span>
                    <span className="p-0.5 ml-1">k</span>
                    <span className="p-0.5 ml-1 text-muted-foreground">x</span>
                </h1>
            </div>
        </SidebarHeader>
    )
}