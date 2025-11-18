export interface Cheatsheet {
  id: string;
  name: string;
  description?: string;
  category?: string;
  source: 'local' | 'github' | 'community' | 'generated';
  author?: string;
  tags?: string[];
  createdAt: string;
  updatedAt: string;
  version?: string;
}

export interface Command {
  id: string;
  cheatsheetId: string;
  name: string;
  description: string;
  command: string;
  category?: string;
  usageCount: number;
  isFavorite?: boolean;
  parameters?: CommandParameter[];
  examples?: string[];
  tags?: string[];
  createdAt: string;
  updatedAt: string;
}

export interface CommandParameter {
  name: string;
  description: string;
  required: boolean;
  type?: string;
  default?: string;
}

export interface UserPreferences {
  id: string;
  userId: string;
  theme: 'light' | 'dark' | 'auto';
  sidebarPosition: 'left' | 'right';
  sidebarWidth: number;
  keyboardShortcuts: Record<string, string>;
  favoriteCheatsheets: string[];
  recentCheatsheets: string[];
  searchHistory: string[];
  autoDetectApp: boolean;
  showTooltips: boolean;
  copyNotification: boolean;
  startupWithWindows: boolean;
  llmProvider?: string;
  llmApiKey?: string;
  language: string;
}

export interface SearchResult {
  id: string;
  type: 'cheatsheet' | 'command';
  name: string;
  description: string;
  cheatsheetName?: string;
  score: number;
}

export interface UsageStats {
  period: string;
  totalUsage: number;
  topCommands: CommandUsage[];
  topCheatsheets: CheatsheetUsage[];
  usageBySource: UsageBySource;
  usageByHour: HourlyUsage[];
}

export interface CommandUsage {
  commandId: string;
  name: string;
  count: number;
}

export interface CheatsheetUsage {
  cheatsheetId: string;
  name: string;
  count: number;
}

export interface UsageBySource {
  contextMenu: number;
  sidebar: number;
  search: number;
  keyboard: number;
  favorite: number;
}

export interface HourlyUsage {
  hour: number;
  count: number;
}