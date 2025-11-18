import React, { useEffect } from 'react';
import { MainLayout } from './components/Layout/MainLayout';
import { setupKeyboardShortcuts } from './utils/keyboard';
import './App.css';

function App() {
  useEffect(() => {
    // Setup global keyboard shortcuts
    const cleanup = setupKeyboardShortcuts();
    return cleanup;
  }, []);

  return (
    <div className="app">
      <MainLayout />
    </div>
  );
}

export default App;