import React from 'react';
import { CommandCard } from './CommandCard';
import { Command } from '../../types';
import './CommandList.css';

interface CommandListProps {
  commands: Command[];
  onCopy: (commandId: string) => void;
}

export const CommandList: React.FC<CommandListProps> = ({
  commands,
  onCopy,
}) => {
  const groupedCommands = commands.reduce((groups, command) => {
    const category = command.category || 'Other';
    if (!groups[category]) {
      groups[category] = [];
    }
    groups[category].push(command);
    return groups;
  }, {} as Record<string, Command[]>);

  const sortedCategories = Object.keys(groupedCommands).sort();

  return (
    <div className="command-list">
      {sortedCategories.length > 1 ? (
        sortedCategories.map(category => (
          <div key={category} className="command-group">
            <h3 className="command-group-title">{category}</h3>
            <div className="command-grid">
              {groupedCommands[category].map(command => (
                <CommandCard
                  key={command.id}
                  command={command}
                  onCopy={() => onCopy(command.id)}
                />
              ))}
            </div>
          </div>
        ))
      ) : (
        <div className="command-grid">
          {commands.map(command => (
            <CommandCard
              key={command.id}
              command={command}
              onCopy={() => onCopy(command.id)}
            />
          ))}
        </div>
      )}
    </div>
  );
};