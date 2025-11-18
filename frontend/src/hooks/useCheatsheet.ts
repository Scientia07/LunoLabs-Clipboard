import { useState, useEffect } from 'react';
import { Cheatsheet } from '../types';
import { apiClient } from '../services/api';

export const useCheatsheet = (id: string) => {
  const [cheatsheet, setCheatsheet] = useState<Cheatsheet | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (id) {
      loadCheatsheet();
    }
  }, [id]);

  const loadCheatsheet = async () => {
    try {
      setLoading(true);
      const data = await apiClient.getCheatsheet(id);
      setCheatsheet(data);
      setError(null);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load cheatsheet');
      setCheatsheet(null);
    } finally {
      setLoading(false);
    }
  };

  return {
    cheatsheet,
    loading,
    error,
    refresh: loadCheatsheet,
  };
};