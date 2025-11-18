import React, { useState } from 'react';
import { Sidebar } from '../Sidebar/Sidebar';
import { CheatsheetView } from '../CheatsheetView/CheatsheetView';
import { SearchBar } from '../Search/SearchBar';
import { Settings } from '../Settings/Settings';
import { useCheatsheets } from '../../hooks/useCheatsheets';
import { usePreferences } from '../../hooks/usePreferences';
import './MainLayout.css';

export const MainLayout: React.FC = () => {
  const [selectedCheatsheetId, setSelectedCheatsheetId] = useState<string | null>(null);
  const [showSettings, setShowSettings] = useState(false);
  const [searchQuery, setSearchQuery] = useState('');

  const { cheatsheets, loading, error } = useCheatsheets();
  const { preferences, updatePreference } = usePreferences();

  const handleSearch = (query: string) => {
    setSearchQuery(query);
  };

  const handleCheatsheetSelect = (id: string) => {
    setSelectedCheatsheetId(id);
    setShowSettings(false);
  };

  const handleSettingsClick = () => {
    setShowSettings(true);
    setSelectedCheatsheetId(null);
  };

  if (loading) {
    return <div className="loading">Loading cheatsheets...</div>;
  }

  if (error) {
    return <div className="error">Error: {error}</div>;
  }

  return (
    <div className={`main-layout theme-${preferences.theme}`}>
      <div className="header">
        <SearchBar onSearch={handleSearch} />
        <button
          className="settings-button"
          onClick={handleSettingsClick}
          aria-label="Settings"
        >
          ⚙️
        </button>
      </div>

      <div className="content">
        <Sidebar
          cheatsheets={cheatsheets}
          favorites={preferences.favoriteCheatsheets}
          selectedId={selectedCheatsheetId}
          onSelect={handleCheatsheetSelect}
          position={preferences.sidebarPosition}
          width={preferences.sidebarWidth}
        />

        <div className="main-content">
          {showSettings ? (
            <Settings
              preferences={preferences}
              onUpdate={updatePreference}
            />
          ) : selectedCheatsheetId ? (
            <CheatsheetView
              cheatsheetId={selectedCheatsheetId}
              searchQuery={searchQuery}
            />
          ) : (
            <div className="welcome">
              <h2>Welcome to Cheatsheet Manager</h2>
              <p>Select a cheatsheet from the sidebar or search for commands</p>
            </div>
          )}
        </div>
      </div>
    </div>
  );
};