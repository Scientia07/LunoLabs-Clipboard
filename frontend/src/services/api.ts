import { Cheatsheet, Command, UserPreferences, SearchResult, UsageStats } from '../types';

const API_BASE_URL = 'http://localhost:3001/api';

class ApiClient {
  private async fetch(url: string, options?: RequestInit) {
    const response = await fetch(`${API_BASE_URL}${url}`, {
      ...options,
      headers: {
        'Content-Type': 'application/json',
        ...options?.headers,
      },
    });

    if (!response.ok) {
      throw new Error(`API Error: ${response.statusText}`);
    }

    return response.json();
  }

  // Cheatsheets
  async getCheatsheets(category?: string, source?: string): Promise<Cheatsheet[]> {
    const params = new URLSearchParams();
    if (category) params.append('category', category);
    if (source) params.append('source', source);

    const response = await this.fetch(`/cheatsheets?${params}`);
    return response.cheatsheets;
  }

  async getCheatsheet(id: string): Promise<Cheatsheet> {
    return this.fetch(`/cheatsheets/${id}`);
  }

  async createCheatsheet(cheatsheet: Partial<Cheatsheet>): Promise<Cheatsheet> {
    return this.fetch('/cheatsheets', {
      method: 'POST',
      body: JSON.stringify(cheatsheet),
    });
  }

  async updateCheatsheet(id: string, updates: Partial<Cheatsheet>): Promise<Cheatsheet> {
    return this.fetch(`/cheatsheets/${id}`, {
      method: 'PUT',
      body: JSON.stringify(updates),
    });
  }

  async deleteCheatsheet(id: string): Promise<void> {
    await this.fetch(`/cheatsheets/${id}`, { method: 'DELETE' });
  }

  async exportCheatsheet(id: string): Promise<any> {
    return this.fetch(`/cheatsheets/${id}/export`);
  }

  // Commands
  async getCommand(id: string): Promise<Command> {
    return this.fetch(`/commands/${id}`);
  }

  async createCommand(command: Partial<Command>): Promise<Command> {
    return this.fetch('/commands', {
      method: 'POST',
      body: JSON.stringify(command),
    });
  }

  async updateCommand(id: string, updates: Partial<Command>): Promise<Command> {
    return this.fetch(`/commands/${id}`, {
      method: 'PUT',
      body: JSON.stringify(updates),
    });
  }

  async deleteCommand(id: string): Promise<void> {
    await this.fetch(`/commands/${id}`, { method: 'DELETE' });
  }

  async copyCommand(id: string, notify: boolean = true): Promise<{ success: boolean; message: string }> {
    return this.fetch(`/commands/${id}/copy?notify=${notify}`, { method: 'POST' });
  }

  async incrementUsage(id: string): Promise<{ usage_count: number }> {
    return this.fetch(`/commands/${id}/increment`, { method: 'POST' });
  }

  // Search
  async search(query: string, category?: string, application?: string): Promise<SearchResult[]> {
    const params = new URLSearchParams({ q: query });
    if (category) params.append('category', category);
    if (application) params.append('application', application);

    const response = await this.fetch(`/search?${params}`);
    return response.results;
  }

  async getSuggestions(prefix: string): Promise<string[]> {
    const response = await this.fetch(`/search/suggestions?prefix=${prefix}`);
    return response.suggestions;
  }

  // Preferences
  async getPreferences(userId: string): Promise<UserPreferences> {
    return this.fetch(`/preferences/${userId}`);
  }

  async updatePreferences(userId: string, updates: Partial<UserPreferences>): Promise<UserPreferences> {
    return this.fetch(`/preferences/${userId}`, {
      method: 'PUT',
      body: JSON.stringify(updates),
    });
  }

  async addFavorite(userId: string, cheatsheetId: string): Promise<void> {
    await this.fetch(`/preferences/${userId}/favorites/${cheatsheetId}`, { method: 'POST' });
  }

  async removeFavorite(userId: string, cheatsheetId: string): Promise<void> {
    await this.fetch(`/preferences/${userId}/favorites/${cheatsheetId}`, { method: 'DELETE' });
  }

  async addToRecent(userId: string, cheatsheetId: string): Promise<void> {
    await this.fetch(`/preferences/${userId}/recent/${cheatsheetId}`, { method: 'POST' });
  }

  async addToSearchHistory(userId: string, query: string): Promise<void> {
    await this.fetch(`/preferences/${userId}/search-history`, {
      method: 'POST',
      body: JSON.stringify({ query }),
    });
  }

  // Usage tracking
  async trackUsage(userId: string, cheatsheetId: string, commandId?: string): Promise<void> {
    await this.fetch(`/usage/${userId}/track`, {
      method: 'POST',
      body: JSON.stringify({ cheatsheetId, usage: { command_id: commandId } }),
    });
  }

  async getUsageStats(userId: string, period: string = 'week'): Promise<UsageStats> {
    return this.fetch(`/usage/${userId}/stats?period=${period}`);
  }

  async getContextSuggestions(userId: string, application: string): Promise<string[]> {
    return this.fetch(`/usage/${userId}/suggestions?application=${application}`);
  }

  // GitHub integration
  async importFromGitHub(url: string): Promise<{ success: boolean; message: string; cheatsheet_id?: string }> {
    return this.fetch('/github/import', {
      method: 'POST',
      body: JSON.stringify({ url }),
    });
  }

  async listGitHubFiles(owner: string, repo: string, path?: string): Promise<any[]> {
    const params = new URLSearchParams({ owner, repo });
    if (path) params.append('path', path);
    return this.fetch(`/github/list?${params}`);
  }

  // LLM integration
  async generateCheatsheet(application: string, customInstructions?: string): Promise<any> {
    return this.fetch('/llm/generate', {
      method: 'POST',
      body: JSON.stringify({ application, custom_instructions: customInstructions }),
    });
  }

  async suggestCommands(context: string, existingCommands: string[]): Promise<Command[]> {
    const response = await this.fetch('/llm/suggest', {
      method: 'POST',
      body: JSON.stringify({ context, existing_commands: existingCommands }),
    });
    return response.commands;
  }

  // Context menu
  async registerContextMenu(): Promise<{ success: boolean; message: string }> {
    return this.fetch('/context-menu/register', { method: 'POST' });
  }

  async unregisterContextMenu(): Promise<{ success: boolean; message: string }> {
    return this.fetch('/context-menu/unregister', { method: 'DELETE' });
  }
}

export const apiClient = new ApiClient();