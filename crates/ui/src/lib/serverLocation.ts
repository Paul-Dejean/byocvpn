import { getRegionInfo } from "../constants/regionInfo";
import { CloudProviderName } from "../types";
import { getCountryName } from "./countryName";

export interface ServerLocationDescription {
  countryCode: string;
  countryName: string;
  city: string;
  label: string;
}

export function describeServerLocation(
  provider: CloudProviderName,
  region: string,
): ServerLocationDescription {
  const regionInfo = getRegionInfo(provider, region);
  const countryName = getCountryName(regionInfo.countryCode) || region;
  const city = regionInfo.city || region;
  const label = countryName === city ? countryName : `${countryName}, ${city}`;
  return { countryCode: regionInfo.countryCode, countryName, city, label };
}
