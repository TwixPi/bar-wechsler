// SPDX-License-Identifier: GPL-2.0-or-later
// Startet Bar-Wechsler.exe mit OBS zusammen, ohne Fenster, und wieder neu, falls es abstürzt. Endet OBS, endet auch das Programm
#include "grund.hpp"
#include <windows.h>

static HANDLE prozess = nullptr;
static long long gestartet = 0;

void dienstTakt() // etwa jede Sekunde
{
	if (prozess && WaitForSingleObject(prozess, 0) == WAIT_TIMEOUT)
		return;
	if (prozess) {
		CloseHandle(prozess);
		prozess = nullptr;
	}
	const char *welche = gibt("Bar-Wechsler.exe") ? "Bar-Wechsler.exe" : "Bar-Wechsler.alt.exe"; // ging der PC mitten im Update aus, liegt nur die alte da
	if (!gibt(welche) || uhr() - gestartet < 10000)
		return;
	gestartet = uhr();
	wchar_t *exe = nullptr, *dll = nullptr;
	os_utf8_to_wcs_ptr(pfad(welche).c_str(), 0, &exe);
	os_utf8_to_wcs_ptr(obs_get_module_binary_path(obs_current_module()), 0, &dll);
	std::wstring zeile = L"\"" + std::wstring(exe) + L"\" dienst " + std::to_wstring(GetCurrentProcessId()) + L" \"" + (dll ? dll : L"") + L"\"";
	bfree(exe);
	bfree(dll);
	STARTUPINFOW s = {};
	s.cb = sizeof s;
	PROCESS_INFORMATION p = {};
	if (CreateProcessW(nullptr, zeile.data(), nullptr, nullptr, FALSE, CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS, nullptr, nullptr, &s, &p)) {
		CloseHandle(p.hThread);
		prozess = p.hProcess;
		sag(LOG_INFO, "Dienst gestartet, Prozess %lu", p.dwProcessId);
	} else
		sag(LOG_WARNING, "Dienst startet nicht: Fehler %lu", GetLastError());
}
bool dienstDa() { return prozess && WaitForSingleObject(prozess, 0) == WAIT_TIMEOUT; }
