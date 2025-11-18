import React from 'react';
import { Cheatsheet } from '../../types';

interface CheatsheetListProps {
  cheatsheets: Cheatsheet[];
  favorites: string[];
  selectedId: string | null;
  onSelect: (id: string) => void;
}

export const CheatsheetList: React.FC<CheatsheetListProps> = ({
  cheatsheets,
  favorites,
  selectedId,
  onSelect,
}) => {
  return (
    <div className="cheatsheet-list">
      {cheatsheets.map(cheatsheet => (
        <button
          key={cheatsheet.id}
          className={`cheatsheet-item ${selectedId === cheatsheet.id ? 'selected' : ''}`}
          onClick={() => onSelect(cheatsheet.id)}
        >
          <div className="cheatsheet-item-content">
            <span className="cheatsheet-name">{cheatsheet.name}</span>
            {favorites.includes(cheatsheet.id) && (
              <span className="favorite-indicator">⭐</span>
            )}
          </div>
          {cheatsheet.category && (
            <span className="cheatsheet-category">{cheatsheet.category}</span>
          )}
        </button>
      ))}
    </div>
  );
};