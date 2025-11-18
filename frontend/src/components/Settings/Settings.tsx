import React, { useState } from 'react';
import { UserPreferences } from '../../types';
import './Settings.css';

interface SettingsProps {
  preferences: UserPreferences;
  onUpdate: (updates: Partial<UserPreferences>) => void;
}

export const Settings: React.FC<SettingsProps> = ({
  preferences,
  onUpdate,
}) => {
  const [activeTab, setActiveTab] = useState<'general' | 'appearance' | 'shortcuts' | 'advanced'>('general');
  const [llmApiKey, setLlmApiKey] = useState(preferences.llmApiKey || '');

  const handleThemeChange = (theme: 'light' | 'dark' | 'auto') => {
    onUpdate({ theme });
  };

  const handleSidebarPositionChange = (position: 'left' | 'right') => {
    onUpdate({ sidebarPosition: position });
  };

  const handleToggle = (key: keyof UserPreferences) => {
    onUpdate({ [key]: !preferences[key] });
  };

  const handleLlmProviderChange = (provider: string) => {
    onUpdate({ llmProvider: provider });
  };

  const handleSaveLlmKey = () => {
    onUpdate({ llmApiKey });
  };

  return (
    <div className="settings">
      <h2>Settings</h2>

      <div className="settings-tabs">
        <button
          className={`tab ${activeTab === 'general' ? 'active' : ''}`}
          onClick={() => setActiveTab('general')}
        >
          General
        </button>
        <button
          className={`tab ${activeTab === 'appearance' ? 'active' : ''}`}
          onClick={() => setActiveTab('appearance')}
        >
          Appearance
        </button>
        <button
          className={`tab ${activeTab === 'shortcuts' ? 'active' : ''}`}
          onClick={() => setActiveTab('shortcuts')}
        >
          Shortcuts
        </button>
        <button
          className={`tab ${activeTab === 'advanced' ? 'active' : ''}`}
          onClick={() => setActiveTab('advanced')}
        >
          Advanced
        </button>
      </div>

      <div className="settings-content">
        {activeTab === 'general' && (
          <div className="settings-section">
            <h3>General Settings</h3>

            <div className="setting-item">
              <label className="setting-label">
                <input
                  type="checkbox"
                  checked={preferences.autoDetectApp}
                  onChange={() => handleToggle('autoDetectApp')}
                />
                Auto-detect active application
              </label>
              <p className="setting-description">
                Automatically show relevant cheatsheets based on the active application
              </p>
            </div>

            <div className="setting-item">
              <label className="setting-label">
                <input
                  type="checkbox"
                  checked={preferences.showTooltips}
                  onChange={() => handleToggle('showTooltips')}
                />
                Show tooltips
              </label>
              <p className="setting-description">
                Display helpful tooltips throughout the application
              </p>
            </div>

            <div className="setting-item">
              <label className="setting-label">
                <input
                  type="checkbox"
                  checked={preferences.copyNotification}
                  onChange={() => handleToggle('copyNotification')}
                />
                Show copy notifications
              </label>
              <p className="setting-description">
                Display a notification when commands are copied to clipboard
              </p>
            </div>

            <div className="setting-item">
              <label className="setting-label">
                <input
                  type="checkbox"
                  checked={preferences.startupWithWindows}
                  onChange={() => handleToggle('startupWithWindows')}
                />
                Start with Windows
              </label>
              <p className="setting-description">
                Launch Cheatsheet Manager when Windows starts
              </p>
            </div>
          </div>
        )}

        {activeTab === 'appearance' && (
          <div className="settings-section">
            <h3>Appearance</h3>

            <div className="setting-item">
              <label className="setting-label">Theme</label>
              <div className="radio-group">
                <label>
                  <input
                    type="radio"
                    name="theme"
                    value="light"
                    checked={preferences.theme === 'light'}
                    onChange={() => handleThemeChange('light')}
                  />
                  Light
                </label>
                <label>
                  <input
                    type="radio"
                    name="theme"
                    value="dark"
                    checked={preferences.theme === 'dark'}
                    onChange={() => handleThemeChange('dark')}
                  />
                  Dark
                </label>
                <label>
                  <input
                    type="radio"
                    name="theme"
                    value="auto"
                    checked={preferences.theme === 'auto'}
                    onChange={() => handleThemeChange('auto')}
                  />
                  Auto
                </label>
              </div>
            </div>

            <div className="setting-item">
              <label className="setting-label">Sidebar Position</label>
              <div className="radio-group">
                <label>
                  <input
                    type="radio"
                    name="sidebar"
                    value="left"
                    checked={preferences.sidebarPosition === 'left'}
                    onChange={() => handleSidebarPositionChange('left')}
                  />
                  Left
                </label>
                <label>
                  <input
                    type="radio"
                    name="sidebar"
                    value="right"
                    checked={preferences.sidebarPosition === 'right'}
                    onChange={() => handleSidebarPositionChange('right')}
                  />
                  Right
                </label>
              </div>
            </div>

            <div className="setting-item">
              <label className="setting-label">
                Sidebar Width: {preferences.sidebarWidth}px
              </label>
              <input
                type="range"
                min="200"
                max="400"
                value={preferences.sidebarWidth}
                onChange={(e) => onUpdate({ sidebarWidth: parseInt(e.target.value) })}
              />
            </div>
          </div>
        )}

        {activeTab === 'shortcuts' && (
          <div className="settings-section">
            <h3>Keyboard Shortcuts</h3>

            <div className="shortcuts-list">
              <div className="shortcut-item">
                <span className="shortcut-action">Search</span>
                <span className="shortcut-keys">Ctrl + K</span>
              </div>
              <div className="shortcut-item">
                <span className="shortcut-action">Copy Command</span>
                <span className="shortcut-keys">Ctrl + C</span>
              </div>
              <div className="shortcut-item">
                <span className="shortcut-action">Toggle Favorites</span>
                <span className="shortcut-keys">Ctrl + F</span>
              </div>
              <div className="shortcut-item">
                <span className="shortcut-action">Settings</span>
                <span className="shortcut-keys">Ctrl + ,</span>
              </div>
              <div className="shortcut-item">
                <span className="shortcut-action">New Cheatsheet</span>
                <span className="shortcut-keys">Ctrl + N</span>
              </div>
            </div>

            <p className="setting-description">
              Keyboard shortcuts cannot be customized in this version
            </p>
          </div>
        )}

        {activeTab === 'advanced' && (
          <div className="settings-section">
            <h3>Advanced Settings</h3>

            <div className="setting-item">
              <label className="setting-label">LLM Provider</label>
              <select
                value={preferences.llmProvider || 'openai'}
                onChange={(e) => handleLlmProviderChange(e.target.value)}
              >
                <option value="openai">OpenAI</option>
                <option value="anthropic">Anthropic</option>
                <option value="none">None</option>
              </select>
            </div>

            {preferences.llmProvider && preferences.llmProvider !== 'none' && (
              <div className="setting-item">
                <label className="setting-label">API Key</label>
                <div className="api-key-input">
                  <input
                    type="password"
                    value={llmApiKey}
                    onChange={(e) => setLlmApiKey(e.target.value)}
                    placeholder="Enter your API key"
                  />
                  <button onClick={handleSaveLlmKey}>Save</button>
                </div>
                <p className="setting-description">
                  Required for AI-powered cheatsheet generation
                </p>
              </div>
            )}

            <div className="setting-item">
              <label className="setting-label">Language</label>
              <select
                value={preferences.language}
                onChange={(e) => onUpdate({ language: e.target.value })}
              >
                <option value="en">English</option>
                <option value="es">Spanish</option>
                <option value="fr">French</option>
                <option value="de">German</option>
                <option value="ja">Japanese</option>
                <option value="zh">Chinese</option>
              </select>
            </div>

            <div className="setting-item">
              <button className="danger-button">
                Clear All Data
              </button>
              <p className="setting-description">
                Remove all cheatsheets and settings. This action cannot be undone.
              </p>
            </div>
          </div>
        )}
      </div>
    </div>
  );
};