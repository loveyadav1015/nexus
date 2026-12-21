const { GATEWAY_URL, GATEWAY_INTERNAL_SECRET } = require('../config/env');

/**
 * Forward a real-time event to the Rust `nexus-gateway` via POST /internal/publish.
 * No-ops when GATEWAY_URL is unset so standalone Socket.io mode works unchanged.
 */
const publishGatewayEvent = (room, event, data) => {
  if (!GATEWAY_URL) return;

  const baseUrl = GATEWAY_URL.replace(/\/+$/, '');
  const headers = { 'Content-Type': 'application/json' };
  if (GATEWAY_INTERNAL_SECRET) {
    headers['x-internal-secret'] = GATEWAY_INTERNAL_SECRET;
  }

  fetch(`${baseUrl}/internal/publish`, {
    method: 'POST',
    headers,
    body: JSON.stringify({ room, event, data }),
    signal: AbortSignal.timeout(2000),
  }).catch((err) => {
    console.error('Failed to publish event to nexus-gateway:', err.message);
  });
};

const emitToRoom = (io, room, event, data) => {
  if (io) {
    io.to(room).emit(event, data);
  }
  publishGatewayEvent(room, event, data);
};

const emitGlobal = (io, event, data) => {
  if (io) {
    io.emit(event, data);
  }
  publishGatewayEvent('*', event, data);
};

module.exports = { publishGatewayEvent, emitToRoom, emitGlobal };
