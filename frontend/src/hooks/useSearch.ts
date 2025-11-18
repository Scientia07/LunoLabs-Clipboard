import { useState, useCallback } from 'react';
import { SearchResult } from '../types';
import { apiClient } from '../services/api';

export const useSearch = () => {
  const [results, setResults] = useState<SearchResult[]>([]);
  const [suggestions, setSuggestions] = useState<string[]>([]);
  const [searchHistory, setSearchHistory] = useState<string[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const search = useCallback(async (query: string, category?: string, application?: string) => {
    if (!query || query.length < 2) {
      setResults([]);
      return;
    }

    try {
      setLoading(true);
      setError(null);

      const [searchResults, searchSuggestions] = await Promise.all([
        apiClient.search(query, category, application),
        apiClient.getSuggestions(query),
      ]);

      setResults(searchResults);
      setSuggestions(searchSuggestions);

      // Add to search history
      setSearchHistory(prev => {
        const updated = [query, ...prev.filter(q => q !== query)];
        return updated.slice(0, 10); // Keep last 10 searches
      });

      // Save to API
      apiClient.addToSearchHistory('default-user', query).catch(console.error);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Search failed');
      setResults([]);
    } finally {
      setLoading(false);
    }
  }, []);

  const clearHistory = () => {
    setSearchHistory([]);
  };

  return {
    results,
    suggestions,
    searchHistory,
    loading,
    error,
    search,
    clearHistory,
  };
};