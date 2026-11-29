FROM node:20.15.1-alpine AS parcel-worker
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci --omit=dev
COPY . .
USER node
CMD ["node", "worker.js"]
