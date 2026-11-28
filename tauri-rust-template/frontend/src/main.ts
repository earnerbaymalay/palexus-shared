// Frontend entry point for the Tauri application

import './styles.css'
import { invoke } from '@tauri-apps/api/core'

/** Mirrors `tauri_core::commands::SystemInfo`. */
interface SystemInfo {
  os: string
  arch: string
  app_version: string
  tauri_version: string
  cpus: number
}

interface LogEntry {
  timestamp: string
  level: 'info' | 'warn' | 'error'
  message: string
}

class App {
  private logContainer: HTMLElement
  private logs: LogEntry[] = []

  constructor() {
    this.logContainer = document.getElementById('log')!
    this.init()
  }

  async init() {
    this.setupEventListeners()
    await this.loadSystemInfo()
    this.log('info', 'Application initialized')
  }

  setupEventListeners() {
    // Greet button
    document.getElementById('greet-btn')?.addEventListener('click', () => this.greet())

    // Config button
    document.getElementById('config-btn')?.addEventListener('click', () => this.showConfig())

  }

  async loadSystemInfo() {
    try {
      const info = await invoke<SystemInfo>('system_info')
      document.getElementById('platform')!.textContent = info.os
      document.getElementById('arch')!.textContent = info.arch
      document.getElementById('cpus')!.textContent = String(info.cpus)
      document.getElementById('versions')!.textContent = `${info.app_version} / ${info.tauri_version}`
    } catch (error) {
      this.log('error', `Failed to load system info: ${error}`)
    }
  }

  async greet() {
    this.log('info', 'Calling greet command...')
    try {
      const result = await invoke<string>('greet', { name: 'Developer' })
      this.log('info', result)
    } catch (error) {
      this.log('error', `Greet failed: ${error}`)
    }
  }

  async showConfig() {
    this.log('info', 'Fetching configuration...')
    try {
      const config = await invoke<any>('get_config')
      this.log('info', `Config: ${JSON.stringify(config, null, 2)}`)
    } catch (error) {
      this.log('error', `Get config failed: ${error}`)
    }
  }

  log(level: LogEntry['level'], message: string) {
    const entry: LogEntry = {
      timestamp: new Date().toISOString(),
      level,
      message,
    }
    this.logs.push(entry)
    this.renderLog()
  }

  renderLog() {
    this.logContainer.innerHTML = this.logs
      .slice(-50) // Keep last 50 entries
      .map(entry => `
        <div class="log-entry log-${entry.level}">
          <span class="log-time">${new Date(entry.timestamp).toLocaleTimeString()}</span>
          <span class="log-level">[${entry.level.toUpperCase()}]</span>
          <span class="log-message">${this.escapeHtml(entry.message)}</span>
        </div>
      `)
      .join('')

    // Auto-scroll to bottom
    this.logContainer.scrollTop = this.logContainer.scrollHeight
  }

  escapeHtml(text: string): string {
    const div = document.createElement('div')
    div.textContent = text
    return div.innerHTML
  }
}

// Initialize the app when DOM is ready
document.addEventListener('DOMContentLoaded', () => {
  new App()
})