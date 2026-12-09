import { io } from 'socket.io-client';

let socket = null;

/**
 * Lightweight Socket.io-compatible adapter over native WebSocket
 * for connecting to the Rust `nexus-gateway` service (`/ws`).
 */
const createRustGatewaySocket = (gatewayUrl, token) => {
  const listeners = new Map();
  let ws = null;
  let closedManually = false;
  let reconnectTimer = null;
  const pendingQueue = [];

  const dispatch = (event, data) => {
    const handlers = listeners.get(event);
    if (!handlers) return;
    handlers.forEach((fn) => fn(data));
  };

  const buildUrl = () => {
    const base = gatewayUrl.startsWith('ws')
      ? gatewayUrl
      : `${window.location.protocol === 'https:' ? 'wss:' : 'ws:'}//${window.location.host}${gatewayUrl}`;
    const sep = base.includes('?') ? '&' : '?';
    return `${base}${sep}token=${encodeURIComponent(token)}`;
  };

  const connect = () => {
    ws = new WebSocket(buildUrl());

    ws.onopen = () => {
      while (pendingQueue.length > 0 && ws.readyState === WebSocket.OPEN) {
        ws.send(pendingQueue.shift());
      }
    };

    ws.onmessage = (evt) => {
      try {
        const msg = JSON.parse(evt.data);
        if (msg && msg.event) {
          dispatch(msg.event, msg.data);
        }
      } catch (err) {
        console.error('Failed to parse gateway message:', err);
      }
    };

    ws.onclose = () => {
      if (closedManually) return;
      reconnectTimer = setTimeout(connect, 1500);
    };
  };

  connect();

  return {
    on(event, handler) {
      if (!listeners.has(event)) listeners.set(event, new Set());
      listeners.get(event).add(handler);
    },
    off(event, handler) {
      listeners.get(event)?.delete(handler);
    },
    emit(event, data) {
      const payload = JSON.stringify({ event, data });
      if (ws && ws.readyState === WebSocket.OPEN) {
        ws.send(payload);
      } else {
        pendingQueue.push(payload);
      }
    },
    disconnect() {
      closedManually = true;
      if (reconnectTimer) clearTimeout(reconnectTimer);
      if (ws) ws.close();
      listeners.clear();
    },
  };
};

export const connectSocket = (token) => {
  if (socket) return socket;

  const gatewayUrl = import.meta.env.VITE_WS_GATEWAY_URL;
  if (gatewayUrl) {
    socket = createRustGatewaySocket(gatewayUrl, token);
    return socket;
  }

  socket = io('/', {
    auth: { token },
    transports: ['websocket'],
    reconnection: true,
  });
  return socket;
};

export const disconnectSocket = () => {
  if (socket) {
    socket.disconnect();
    socket = null;
  }
};

export const getSocket = () => socket;
