import React, { useState } from 'react';
import { apiClient } from '../../services/api';
import './ImportExport.css';

interface ImportExportProps {
  onImport: () => void;
}

export const ImportExport: React.FC<ImportExportProps> = ({ onImport }) => {
  const [importUrl, setImportUrl] = useState('');
  const [importing, setImporting] = useState(false);
  const [exportId, setExportId] = useState('');
  const [message, setMessage] = useState('');

  const handleImportFromGitHub = async () => {
    if (!importUrl) return;

    setImporting(true);
    setMessage('');

    try {
      const result = await apiClient.importFromGitHub(importUrl);
      if (result.success) {
        setMessage('Cheatsheet imported successfully!');
        onImport();
        setImportUrl('');
      } else {
        setMessage(`Import failed: ${result.message}`);
      }
    } catch (error) {
      setMessage(`Error: ${error instanceof Error ? error.message : 'Unknown error'}`);
    } finally {
      setImporting(false);
    }
  };

  const handleExport = async () => {
    if (!exportId) return;

    try {
      const data = await apiClient.exportCheatsheet(exportId);
      const blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' });
      const url = window.URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `cheatsheet-${exportId}.json`;
      a.click();
      window.URL.revokeObjectURL(url);
      setMessage('Cheatsheet exported successfully!');
    } catch (error) {
      setMessage(`Export failed: ${error instanceof Error ? error.message : 'Unknown error'}`);
    }
  };

  const handleFileImport = async (event: React.ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    if (!file) return;

    try {
      const text = await file.text();
      const data = JSON.parse(text);

      const result = await apiClient.createCheatsheet(data);
      setMessage('Cheatsheet imported from file successfully!');
      onImport();
    } catch (error) {
      setMessage(`Import failed: ${error instanceof Error ? error.message : 'Invalid file format'}`);
    }
  };

  return (
    <div className="import-export">
      <h3>Import & Export Cheatsheets</h3>

      <div className="section">
        <h4>Import from GitHub</h4>
        <div className="input-group">
          <input
            type="text"
            placeholder="Enter GitHub URL"
            value={importUrl}
            onChange={(e) => setImportUrl(e.target.value)}
            disabled={importing}
          />
          <button
            onClick={handleImportFromGitHub}
            disabled={importing || !importUrl}
          >
            {importing ? 'Importing...' : 'Import'}
          </button>
        </div>
      </div>

      <div className="section">
        <h4>Import from File</h4>
        <input
          type="file"
          accept=".json"
          onChange={handleFileImport}
        />
      </div>

      <div className="section">
        <h4>Export Cheatsheet</h4>
        <div className="input-group">
          <input
            type="text"
            placeholder="Enter cheatsheet ID"
            value={exportId}
            onChange={(e) => setExportId(e.target.value)}
          />
          <button
            onClick={handleExport}
            disabled={!exportId}
          >
            Export
          </button>
        </div>
      </div>

      {message && (
        <div className={`message ${message.includes('failed') ? 'error' : 'success'}`}>
          {message}
        </div>
      )}
    </div>
  );
};