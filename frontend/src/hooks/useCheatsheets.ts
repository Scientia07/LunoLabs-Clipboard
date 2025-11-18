import { useState, useEffect } from 'react';
import { Cheatsheet } from '../types';
import { apiClient } from '../services/api';

export const useCheatsheets = () => {
  const [cheatsheets, setCheatsheets] = useState<Cheatsheet[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadCheatsheets();
  }, []);

  const loadCheatsheets = async () => {
    try {
      setLoading(true);
      const data = await apiClient.getCheatsheets();
      setCheatsheets(data);
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load cheatsheets');
    } finally {
      setLoading(false);
    }
  };

  const createCheatsheet = async (cheatsheet: Partial<Cheatsheet>) => {
    try {
      const created = await apiClient.createCheatsheet(cheatsheet);
      setCheatsheets(prev => [...prev, created]);
      return created;
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to create cheatsheet');
      throw err;
    }
  };

  const updateCheatsheet = async (id: string, updates: Partial<Cheatsheet>) => {
    try {
      const updated = await apiClient.updateCheatsheet(id, updates);
      setCheatsheets(prev => prev.map(cs => cs.id === id ? updated : cs));
      return updated;
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to update cheatsheet');
      throw err;
    }
  };

  const deleteCheatsheet = async (id: string) => {
    try {
      await apiClient.deleteCheatsheet(id);
      setCheatsheets(prev => prev.filter(cs => cs.id !== id));
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to delete cheatsheet');
      throw err;
    }
  };

  return {
    cheatsheets,
    loading,
    error,
    refresh: loadCheatsheets,
    createCheatsheet,
    updateCheatsheet,
    deleteCheatsheet,
  };
};