import React, { useState, useEffect } from 'react';
import { CommandList } from '../Commands/CommandList';
import { CheatsheetHeader } from './CheatsheetHeader';
import { useCheatsheet } from '../../hooks/useCheatsheet';
import { useCommands } from '../../hooks/useCommands';
import './CheatsheetView.css';

interface CheatsheetViewProps {
  cheatsheetId: string;
  searchQuery?: string;
}

export const CheatsheetView: React.FC<CheatsheetViewProps> = ({
  cheatsheetId,
  searchQuery,
}) => {
  const { cheatsheet, loading, error } = useCheatsheet(cheatsheetId);
  const { commands, copyToClipboard, incrementUsage } = useCommands(cheatsheetId);
  const [filteredCommands, setFilteredCommands] = useState(commands);

  useEffect(() => {
    if (searchQuery) {
      const filtered = commands.filter(cmd =>
        cmd.name.toLowerCase().includes(searchQuery.toLowerCase()) ||
        cmd.description.toLowerCase().includes(searchQuery.toLowerCase()) ||
        cmd.command.toLowerCase().includes(searchQuery.toLowerCase())
      );
      setFilteredCommands(filtered);
    } else {
      setFilteredCommands(commands);
    }
  }, [commands, searchQuery]);

  const handleCopyCommand = async (commandId: string) => {
    await copyToClipboard(commandId);
    await incrementUsage(commandId);
  };

  if (loading) {
    return <div className="loading">Loading cheatsheet...</div>;
  }

  if (error) {
    return <div className="error">Error: {error}</div>;
  }

  if (!cheatsheet) {
    return <div className="not-found">Cheatsheet not found</div>;
  }

  return (
    <div className="cheatsheet-view">
      <CheatsheetHeader
        name={cheatsheet.name}
        description={cheatsheet.description}
        category={cheatsheet.category}
        source={cheatsheet.source}
        lastUpdated={cheatsheet.updatedAt}
      />

      {searchQuery && (
        <div className="search-info">
          Showing {filteredCommands.length} of {commands.length} commands
          matching "{searchQuery}"
        </div>
      )}

      <CommandList
        commands={filteredCommands}
        onCopy={handleCopyCommand}
      />

      {filteredCommands.length === 0 && (
        <div className="empty-state">
          {searchQuery ? (
            <>
              <p>No commands match your search</p>
              <p className="hint">Try a different search term</p>
            </>
          ) : (
            <>
              <p>No commands in this cheatsheet yet</p>
              <button className="add-command-button">
                + Add Command
              </button>
            </>
          )}
        </div>
      )}
    </div>
  );
};