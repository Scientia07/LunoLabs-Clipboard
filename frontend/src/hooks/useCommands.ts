import { useState, useEffect } from 'react';
import { Command } from '../types';
import { apiClient } from '../services/api';

export const useCommands = (cheatsheetId: string) => {
  const [commands, setCommands] = useState<Command[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (cheatsheetId) {
      // In a real app, we'd fetch commands for this cheatsheet
      // For now, we'll use mock data
      setCommands([]);
      setLoading(false);
    }
  }, [cheatsheetId]);

  const copyToClipboard = async (commandId: string) => {
    try {
      const result = await apiClient.copyCommand(commandId);
      if (!result.success) {
        throw new Error(result.message);
      }
      return true;
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to copy command');
      return false;
    }
  };

  const incrementUsage = async (commandId: string) => {
    try {
      await apiClient.incrementUsage(commandId);
      setCommands(prev => prev.map(cmd =>
        cmd.id === commandId
          ? { ...cmd, usageCount: cmd.usageCount + 1 }
          : cmd
      ));
    } catch (err) {
      console.error('Failed to increment usage:', err);
    }
  };

  const createCommand = async (command: Partial<Command>) => {
    try {
      const created = await apiClient.createCommand({
        ...command,
        cheatsheetId,
      });
      setCommands(prev => [...prev, created]);
      return created;
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to create command');
      throw err;
    }
  };

  const updateCommand = async (id: string, updates: Partial<Command>) => {
    try {
      const updated = await apiClient.updateCommand(id, updates);
      setCommands(prev => prev.map(cmd => cmd.id === id ? updated : cmd));
      return updated;
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to update command');
      throw err;
    }
  };

  const deleteCommand = async (id: string) => {
    try {
      await apiClient.deleteCommand(id);
      setCommands(prev => prev.filter(cmd => cmd.id !== id));
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to delete command');
      throw err;
    }
  };

  return {
    commands,
    loading,
    error,
    copyToClipboard,
    incrementUsage,
    createCommand,
    updateCommand,
    deleteCommand,
  };
};