import path from 'path';
import { app } from 'electron';

type Platform = 'win32' | 'darwin' | 'linux';

const PATHS: Record<Platform, string> = {
    win32: 'win/icon.ico',
    darwin: 'mac/icon.icns',
    linux: 'png/48x48.png',
};

export function getIconPath() {
    const platform = process.platform as Platform;

    const iconPath = PATHS[platform] || PATHS.linux;

    const basePath = app.isPackaged
        ? process.resourcesPath
        : path.join(app.getAppPath(), 'build');

    return path.join(basePath, 'icons', iconPath);
}