'use client'

import React from 'react';
import { 
    Sidebar, 
    SidebarRail,
    SidebarContent, 
    SidebarMenu, 
    SidebarMenuItem, 
    SidebarMenuButton, 
    SidebarMenuSub, 
    SidebarMenuSubButton, 
    SidebarMenuSubItem, 
    SidebarProvider, 
    SidebarTrigger 
} from '@/components/ui/sidebar';

import AppSidebarHeader from './header';
import AppSidebarFooter from './footer';

export default function AppSidebar() {

    return (
        <Sidebar>
            <AppSidebarHeader />
            <AppSidebarFooter />
            <SidebarRail />
        </Sidebar>
    )
}