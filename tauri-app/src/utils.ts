import { BleDevice, read } from '@mnlphlp/plugin-blec';
import { Channel, invoke } from '@tauri-apps/api/core';
import { send } from '@mnlphlp/plugin-blec';

export const SERVICE_UUID = 'B41C9628-F8C3-4F2B-8005-4AC70A4A06BB';
export const STATION_UUID = 'EEC428D7-C63E-4AE8-97FA-3F300C236452';
export const TIMESTAMP_UUID = 'D3DC5E32-DCAC-40D6-A27A-5CDEC9FE221B';

export const startScan = (
	onDevices: (devices: BleDevice[]) => void,
	timeout: number,
) =>
	invoke('scan', {
		onDevices: new Channel(onDevices),
		timeout,
	});

export const writeStationId = async (id: number) => {
	const ts = Date.now();
	const tsData = new DataView(new ArrayBuffer(8));
	tsData.setBigUint64(0, BigInt(ts), true);

	await send(
		TIMESTAMP_UUID,
		new Uint8Array(tsData.buffer),
		'withResponse',
		SERVICE_UUID,
	);
	await send(STATION_UUID, new Uint8Array([id]), 'withResponse', SERVICE_UUID);
};

export const readStationId = () =>
	read(STATION_UUID, SERVICE_UUID).then((data) => data[0]);

export const connectedDevice = (): Promise<BleDevice | null> =>
	invoke('connected_device');
