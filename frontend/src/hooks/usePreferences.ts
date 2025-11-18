import { useState, useEffect } from 'react';
import { UserPreferences } from '../types';
import { apiClient } from '../services/api';

const DEFAULT_PREFERENCES: UserPreferences = {
  id: '',
  userId: 'default-user',
  theme: 'auto',
  sidebarPosition: 'left',
  sidebarWidth: 250,
  keyboardShortcuts: {},
  favoriteCheatsheets: [],
  recentCheatsheets: [],
  searchHistory: [],
  autoDetectApp: true,
  showTooltips: true,
  copyNotification: true,
  startupWithWindows: false,
  language: 'en',
};

export const usePreferences = () => {
  const [preferences, setPreferences] = useState<UserPreferences>(DEFAULT_PREFERENCES);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const userId = 'default-user'; // TODO: Get from auth context

  useEffect(() => {
    loadPreferences();
  }, []);

  const loadPreferences = async () => {
    try {
      setLoading(true);
      const prefs = await apiClient.getPreferences(userId);
      setPreferences(prefs);
      applyTheme(prefs.theme);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load preferences');
      setPreferences(DEFAULT_PREFERENCES);
    } finally {
      setLoading(false);
    }
  };

  const updatePreference = async (updates: Partial<UserPreferences>) => {
    try {
      const updated = await apiClient.updatePreferences(userId, updates);
      setPreferences(updated);

      if (updates.theme) {
        applyTheme(updates.theme);
      }

      return updated;
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to update preferences');
      throw err;
    }
  };

  const applyTheme = (theme: 'light' | 'dark' | 'auto') => {
    const root = document.documentElement;

    if (theme === 'auto') {
      const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches;
      root.setAttribute('data-theme', prefersDark ? 'dark' : 'light');
    } else {
      root.setAttribute('data-theme', theme);
    }
  };

  const addFavorite = async (cheatsheetId: string) => {
    try {
      await apiClient.addFavorite(userId, cheatsheetId);
      setPreferences(prev => ({
        ...prev,
        favoriteCheatsheets: [...prev.favoriteCheatsheets, cheatsheetId],
      }));
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to add favorite');
    }
  };

  const removeFavorite = async (cheatsheetId: string) => {
    try {
      await apiClient.removeFavorite(userId, cheatsheetId);
      setPreferences(prev => ({
        ...prev,
        favoriteCheatsheets: prev.favoriteCheatsheets.filter(id => id !== cheatsheetId),
      }));
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to remove favorite');
    }
  };

  return {
    preferences,
    loading,
    error,
    updatePreference,
    addFavorite,
    removeFavorite,
  };
};