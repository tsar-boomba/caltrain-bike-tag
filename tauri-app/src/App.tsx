import '@mantine/core/styles.css';
import {
	Button,
	Loader,
	MantineProvider,
	Paper,
	Stack,
	Text,
} from '@mantine/core';
import { theme } from './theme';
import {
	BleDevice,
	checkPermissions,
	connect,
	stopScan,
} from '@mnlphlp/plugin-blec';
import { useEffect, useState } from 'react';
import {
	connectedDevice,
	readStationId,
	startScan,
	writeStationId,
} from './utils';
import { modals, ModalsProvider } from '@mantine/modals';

export default function App() {
	const [scanning, setScanning] = useState(false);
	const [devices, setDevices] = useState<BleDevice[]>([]);
	const [connecting, setConnecting] = useState(false);
	const [connectedTo, setConnectedTo] = useState<BleDevice | null>(null);
	const [inProgress, setInProgress] = useState(false);

	// Disconnect on first render, just to make sure we don't have something connected by accident
	useEffect(() => {
		let mounted = true;
		const fn = async () => {
			const connectedDev = await connectedDevice();
			if (mounted && connectedDev) {
				setConnectedTo(connectedDev);
				setDevices([connectedDev]);
			}
		};

		fn();
		return () => {
			mounted = false;
		};
	}, []);

	const scan = async (action: 'start' | 'stop') => {
		const start = action === 'start';
		const perms = await checkPermissions();
		if (!perms) return;

		if (start) {
			await startScan((devices) => {
				const devicesOfInterest = devices.filter((dev) => dev.services.length);
				setDevices(devicesOfInterest);
			}, 10 * 1000);
			setScanning(true);
		} else {
			await stopScan();
			setScanning(false);
		}
	};

	const onDisconnect = () => {
		setConnectedTo(null);
		scan('start');
	};

	const connectToDev = async (dev: BleDevice) => {
		console.log('connecting to', dev);

		setConnecting(true);
		try {
			await scan('stop');

			await connect(dev.address, onDisconnect);

			setConnectedTo(dev);
		} catch (e) {
			console.error(e);
		} finally {
			setConnecting(false);
		}
	};

	return (
		<MantineProvider theme={theme} defaultColorScheme='dark'>
			<ModalsProvider>
				<Stack p='md' align='stretch'>
					<Button onClick={() => scan(scanning ? 'stop' : 'start')}>
						{scanning ? 'Stop' : 'Start'} Scanning
					</Button>
					<Stack align='center' p='md' gap='md'>
						{devices.map((dev) => (
							<Paper key={dev.address} shadow='sm' p='md'>
								<Stack>
									{dev.name}
									{!connectedTo && (
										<Button
											loading={connecting}
											onClick={() => connectToDev(dev)}
										>
											Connect
										</Button>
									)}

									{connectedTo && connectedTo.address === dev.address && (
										<>
											<Button
												loading={inProgress}
												onClick={async () => {
													setInProgress(true);
													try {
														const station = await readStationId();
														modals.open({
															title: 'Curr station',
															children: station,
														});
													} finally {
														setInProgress(false);
													}
												}}
											>
												Read Station
											</Button>
											<Button
												loading={inProgress}
												onClick={async () => {
													setInProgress(true);
													try {
														await writeStationId(Math.floor(Math.random() * 4));
													} finally {
														setInProgress(false);
													}
												}}
											>
												Write Station
											</Button>
										</>
									)}
								</Stack>
							</Paper>
						))}
						{scanning && (
							<Stack align='center'>
								<Loader size='xl' />
								<Text>Scanning...</Text>
							</Stack>
						)}
					</Stack>
				</Stack>
			</ModalsProvider>
		</MantineProvider>
	);
}
