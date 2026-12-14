/*
 * Prepares the generated Android project for the Moodist build:
 * - generates src-tauri/gen/android if it does not exist yet
 * - adds the background playback service (Kotlin + manifest entries)
 * - configures release signing when the keystore secrets are available
 *
 * Runs in CI, where the Android SDK/NDK are installed.
 */
import { execSync } from 'node:child_process';
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from 'node:fs';
import { join } from 'node:path';

const root = process.cwd();
const genAndroid = join(root, 'src-tauri', 'gen', 'android');

if (!existsSync(genAndroid)) {
  execSync('pnpm tauri android init --ci --skip-targets-install', {
    stdio: 'inherit',
  });
}

// Kotlin service
const serviceDir = join(
  genAndroid,
  'app',
  'src',
  'main',
  'java',
  'app',
  'moodist',
  'player',
);

mkdirSync(serviceDir, { recursive: true });

const overlayDir = join(root, 'android-overlay');

for (const file of readdirSync(overlayDir)) {
  if (!file.endsWith('.kt')) continue;

  copyFileSync(join(overlayDir, file), join(serviceDir, file));
}

// Android manifest
const manifestPath = join(genAndroid, 'app', 'src', 'main', 'AndroidManifest.xml');
let manifest = readFileSync(manifestPath, 'utf8');

const permissions = [
  'android.permission.FOREGROUND_SERVICE',
  'android.permission.FOREGROUND_SERVICE_MEDIA_PLAYBACK',
  'android.permission.POST_NOTIFICATIONS',
];

for (const permission of permissions) {
  if (!manifest.includes(permission)) {
    manifest = manifest.replace(
      /(<manifest[^>]*>)/,
      `$1\n    <uses-permission android:name="${permission}" />`,
    );
  }
}

const serviceName = 'app.moodist.player.PlaybackService';

if (!manifest.includes(serviceName)) {
  manifest = manifest.replace(
    '</application>',
    `    <service android:name="${serviceName}" android:exported="false" android:foregroundServiceType="mediaPlayback" />\n    </application>`,
  );
}

writeFileSync(manifestPath, manifest);

// Optional release signing
const keystore = process.env.ANDROID_KEY_BASE64;

if (keystore) {
  const keystorePath = join(genAndroid, 'release.keystore');

  writeFileSync(keystorePath, Buffer.from(keystore, 'base64'));

  const properties = [
    `storeFile=${keystorePath.replace(/\\/g, '\\\\')}`,
    `storePassword=${process.env.ANDROID_KEY_PASSWORD ?? ''}`,
    `keyAlias=${process.env.ANDROID_KEY_ALIAS ?? ''}`,
    `keyPassword=${process.env.ANDROID_KEY_PASSWORD ?? ''}`,
  ].join('\n');

  writeFileSync(join(genAndroid, 'keystore.properties'), `${properties}\n`);
  console.log('Android release signing configured.');
} else {
  console.log('No keystore secret found; release builds will be unsigned.');
}

console.log('Android project prepared.');
