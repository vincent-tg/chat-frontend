// ShadCN-inspired design tokens and utility classes

pub mod classes {
    // Colors - Slate palette
    pub const BG_PRIMARY: &str = "bg-white dark:bg-slate-950";
    pub const BG_SECONDARY: &str = "bg-slate-50 dark:bg-slate-900";
    pub const BG_MUTED: &str = "bg-slate-100 dark:bg-slate-800";
    pub const BORDER: &str = "border-slate-200 dark:border-slate-800";
    pub const TEXT_PRIMARY: &str = "text-slate-950 dark:text-slate-50";
    pub const TEXT_SECONDARY: &str = "text-slate-600 dark:text-slate-400";
    pub const TEXT_MUTED: &str = "text-slate-500 dark:text-slate-500";
    
    // Spacing
    pub const P_1: &str = "p-1"; // 0.25rem
    pub const P_2: &str = "p-2"; // 0.5rem
    pub const P_3: &str = "p-3"; // 0.75rem
    pub const P_4: &str = "p-4"; // 1rem
    pub const P_6: &str = "p-6"; // 1.5rem
    
    pub const M_1: &str = "m-1";
    pub const M_2: &str = "m-2";
    pub const M_3: &str = "m-3";
    pub const M_4: &str = "m-4";
    
    pub const GAP_2: &str = "gap-2";
    pub const GAP_4: &str = "gap-4";
    
    // Border radius
    pub const ROUNDED_SM: &str = "rounded-sm"; // 0.125rem
    pub const ROUNDED: &str = "rounded-md"; // 0.375rem
    pub const ROUNDED_LG: &str = "rounded-lg"; // 0.5rem
    pub const ROUNDED_FULL: &str = "rounded-full";
    
    // Shadows
    pub const SHADOW_SM: &str = "shadow-sm";
    pub const SHADOW: &str = "shadow";
    pub const SHADOW_MD: &str = "shadow-md";
    
    // Typography
    pub const TEXT_XS: &str = "text-xs";
    pub const TEXT_SM: &str = "text-sm";
    pub const TEXT_BASE: &str = "text-base";
    pub const TEXT_LG: &str = "text-lg";
    pub const TEXT_XL: &str = "text-xl";
    pub const TEXT_2XL: &str = "text-2xl";
    pub const FONT_MEDIUM: &str = "font-medium";
    pub const FONT_SEMIBOLD: &str = "font-semibold";
    pub const FONT_BOLD: &str = "font-bold";
    
    // Layout
    pub const FLEX: &str = "flex";
    pub const FLEX_COL: &str = "flex flex-col";
    pub const FLEX_ROW: &str = "flex flex-row";
    pub const ITEMS_CENTER: &str = "items-center";
    pub const JUSTIFY_CENTER: &str = "justify-center";
    pub const JUSTIFY_BETWEEN: &str = "justify-between";
    pub const W_FULL: &str = "w-full";
    pub const H_FULL: &str = "h-full";
    
    // Interactive
    pub const CURSOR_POINTER: &str = "cursor-pointer";
    pub const HOVER_OPACITY: &str = "hover:opacity-80";
    pub const TRANSITION: &str = "transition-all";
}

// Inline styles matching ShadCN design system
pub fn get_shadcn_styles() -> &'static str {
    r#"
    <style>
        * {
            box-sizing: border-box;
        }
        
        body {
            margin: 0;
            padding: 0;
            font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif;
            background-color: hsl(0, 0%, 100%);
            color: hsl(222.2, 84%, 4.9%);
        }
        
        @media (prefers-color-scheme: dark) {
            body {
                background-color: hsl(222.2, 47.4%, 11.2%);
                color: hsl(210, 40%, 98%);
            }
        }
        
        .shadcn-button {
            display: inline-flex;
            align-items: center;
            justify-content: center;
            border-radius: 0.375rem;
            font-size: 0.875rem;
            font-weight: 500;
            height: 2.25rem;
            padding: 0 1rem;
            transition: all 0.2s;
            border: 1px solid transparent;
            cursor: pointer;
        }
        
        .shadcn-button:disabled {
            opacity: 0.5;
            cursor: not-allowed;
        }
        
        .shadcn-button-default {
            background-color: hsl(222.2, 47.4%, 11.2%);
            color: hsl(210, 40%, 98%);
        }
        
        .shadcn-button-default:hover:not(:disabled) {
            background-color: hsl(222.2, 47.4%, 15%);
        }
        
        .shadcn-button-outline {
            background-color: transparent;
            border-color: hsl(214.3, 31.8%, 91.4%);
            color: hsl(222.2, 47.4%, 11.2%);
        }
        
        .shadcn-button-outline:hover:not(:disabled) {
            background-color: hsl(210, 40%, 96.1%);
        }
        
        .shadcn-button-ghost {
            background-color: transparent;
            color: hsl(222.2, 47.4%, 11.2%);
        }
        
        .shadcn-button-ghost:hover:not(:disabled) {
            background-color: hsl(210, 40%, 96.1%);
        }
        
        .shadcn-input {
            display: flex;
            height: 2.25rem;
            width: 100%;
            border-radius: 0.375rem;
            border: 1px solid hsl(214.3, 31.8%, 91.4%);
            background-color: hsl(0, 0%, 100%);
            padding: 0 0.75rem;
            font-size: 0.875rem;
            transition: all 0.2s;
        }
        
        .shadcn-input:focus {
            outline: none;
            ring: 2px;
            ring-color: hsl(222.2, 47.4%, 11.2%);
            border-color: hsl(222.2, 47.4%, 11.2%);
        }
        
        .shadcn-card {
            border-radius: 0.5rem;
            border: 1px solid hsl(214.3, 31.8%, 91.4%);
            background-color: hsl(0, 0%, 100%);
            box-shadow: 0 1px 2px 0 rgba(0, 0, 0, 0.05);
        }
        
        .shadcn-avatar {
            display: flex;
            align-items: center;
            justify-content: center;
            border-radius: 50%;
            background-color: hsl(210, 40%, 96.1%);
            color: hsl(222.2, 47.4%, 11.2%);
            font-weight: 500;
            font-size: 0.875rem;
        }
        
        .shadcn-badge {
            display: inline-flex;
            align-items: center;
            border-radius: 9999px;
            padding: 0.125rem 0.625rem;
            font-size: 0.75rem;
            font-weight: 500;
            transition: all 0.2s;
        }
        
        .shadcn-badge-default {
            background-color: hsl(210, 40%, 96.1%);
            color: hsl(222.2, 47.4%, 11.2%);
        }
        
        .shadcn-badge-online {
            background-color: hsl(142.1, 76.2%, 36.3%);
            color: white;
        }
        
        .shadcn-scroll-area {
            overflow-y: auto;
            scrollbar-width: thin;
        }
        
        .shadcn-separator {
            height: 1px;
            width: 100%;
            background-color: hsl(214.3, 31.8%, 91.4%);
            margin: 0.5rem 0;
        }
        
        @media (prefers-color-scheme: dark) {
            .shadcn-button-default {
                background-color: hsl(210, 40%, 98%);
                color: hsl(222.2, 47.4%, 11.2%);
            }
            
            .shadcn-button-default:hover:not(:disabled) {
                background-color: hsl(210, 40%, 90%);
            }
            
            .shadcn-button-outline {
                border-color: hsl(217.2, 32.6%, 17.5%);
                color: hsl(210, 40%, 98%);
            }
            
            .shadcn-button-outline:hover:not(:disabled) {
                background-color: hsl(217.2, 32.6%, 17.5%);
            }
            
            .shadcn-button-ghost {
                color: hsl(210, 40%, 98%);
            }
            
            .shadcn-button-ghost:hover:not(:disabled) {
                background-color: hsl(217.2, 32.6%, 17.5%);
            }
            
            .shadcn-input {
                background-color: hsl(222.2, 47.4%, 11.2%);
                border-color: hsl(217.2, 32.6%, 17.5%);
                color: hsl(210, 40%, 98%);
            }
            
            .shadcn-input:focus {
                border-color: hsl(210, 40%, 98%);
            }
            
            .shadcn-card {
                background-color: hsl(222.2, 47.4%, 11.2%);
                border-color: hsl(217.2, 32.6%, 17.5%);
            }
            
            .shadcn-avatar {
                background-color: hsl(217.2, 32.6%, 17.5%);
                color: hsl(210, 40%, 98%);
            }
            
            .shadcn-badge-default {
                background-color: hsl(217.2, 32.6%, 17.5%);
                color: hsl(210, 40%, 98%);
            }
            
            .shadcn-separator {
                background-color: hsl(217.2, 32.6%, 17.5%);
            }
        }
    </style>
    "#
}

