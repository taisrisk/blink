import { Outlet, Link } from 'react-router-dom';

export default function Layout() {
    return (
        <div className="flex h-screen bg-black text-white font-sans">
            <nav className="w-64 bg-[#111] p-4 flex flex-col gap-2">
                <div className="text-2xl font-bold mb-8 text-[#fffdc7]">blink</div>
                <Link to="/" className="hover:bg-[#222] p-2 rounded">Dashboard</Link>
                <Link to="/chat" className="hover:bg-[#222] p-2 rounded">Chat App</Link>
                <Link to="/marketplace" className="hover:bg-[#222] p-2 rounded">Marketplace</Link>
                <Link to="/settings" className="hover:bg-[#222] p-2 rounded">Settings</Link>
            </nav>
            <main className="flex-1 overflow-auto">
                <Outlet />
            </main>
        </div>
    );
}
